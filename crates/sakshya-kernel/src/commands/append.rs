//! Event append pipeline: the core of the kernel's trusted computing base.

use crate::error::KernelResult;
use rusqlite::{params, Transaction};
use sakshya_types::{
    canonical::CanonicalJson,
    crypto::{domain, Blake3Hash, SigningKeyPair},
    event::{Event, EventPayload, PAYLOAD_SCHEMA_VERSION},
    ActorId, CaseId, DeviceId, EventId, SigningKeyId, TenantId, Timestamp,
};

/// Context for appending events.
pub struct AppendContext {
    pub tenant_id: TenantId,
    pub actor_id: ActorId,
    pub device_id: DeviceId,
    pub signing_key: Option<(SigningKeyId, SigningKeyPair)>,
}

/// Event appender: handles the append pipeline.
pub struct EventAppender;

impl EventAppender {
    /// Append an event to the case event log.
    ///
    /// This is the core append pipeline:
    /// 1. Generate event_id (ULID)
    /// 2. Get recorded_at timestamp
    /// 3. Canonicalize payload JSON
    /// 4. Get prev_event_hash (chain head for this case)
    /// 5. Compute event_hash = BLAKE3(domain || event_id || case_id || actor_id || device_id || recorded_at || prev_event_hash || payload_bytes)
    /// 6. Compute chain_head_hash = BLAKE3(domain || event_hash || prev_chain_head)
    /// 7. Optionally sign chain_head_hash
    /// 8. Insert event row
    pub fn append(
        tx: &Transaction<'_>,
        ctx: &AppendContext,
        case_id: CaseId,
        payload: EventPayload,
    ) -> KernelResult<Event> {
        let event_id = EventId::new();
        let recorded_at = Timestamp::now();
        let event_type = payload.event_type();

        // Canonicalize payload
        let canonical_payload = CanonicalJson::serialize(&payload)?;

        // Get previous event hash and chain head for this case
        let (prev_event_hash, prev_chain_head) = Self::get_chain_state(tx, &case_id)?;

        // Compute event hash (domain-separated)
        let event_hash = Self::compute_event_hash(
            &event_id,
            &case_id,
            &ctx.actor_id,
            &ctx.device_id,
            &recorded_at,
            prev_event_hash.as_ref(),
            canonical_payload.as_bytes(),
        );

        // Compute chain head hash
        let chain_head_hash = Self::compute_chain_head(&event_hash, prev_chain_head.as_ref());

        // Sign if key provided
        let (signing_key_id, signature) = if let Some((key_id, key_pair)) = &ctx.signing_key {
            let sig = key_pair.sign(chain_head_hash.as_bytes());
            (Some(key_id.clone()), Some(sig))
        } else {
            (None, None)
        };

        // Insert event
        tx.execute(
            "INSERT INTO case_event_log (
                event_id, tenant_id, case_id, actor_id, device_id,
                event_type, payload_json, payload_schema_version, recorded_at,
                prev_event_hash, event_hash, chain_head_hash,
                signing_key_id, signature
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                event_id.to_string(),
                ctx.tenant_id.to_string(),
                case_id.to_string(),
                ctx.actor_id.to_string(),
                ctx.device_id.to_string(),
                event_type.as_str(),
                canonical_payload.as_str(),
                PAYLOAD_SCHEMA_VERSION,
                recorded_at.to_rfc3339(),
                prev_event_hash.as_ref().map(|h| h.as_bytes().to_vec()),
                event_hash.as_bytes().to_vec(),
                chain_head_hash.as_bytes().to_vec(),
                signing_key_id.as_ref().map(|k| k.to_string()),
                signature.as_ref().map(|s| s.as_bytes().to_vec()),
            ],
        )?;

        Ok(Event {
            event_id,
            tenant_id: ctx.tenant_id,
            case_id,
            actor_id: ctx.actor_id,
            device_id: ctx.device_id,
            event_type,
            payload,
            payload_schema_version: PAYLOAD_SCHEMA_VERSION,
            recorded_at,
            prev_event_hash,
            event_hash,
            chain_head_hash,
            signing_key_id,
            signature,
        })
    }

    /// Get the current chain state for a case.
    fn get_chain_state(
        tx: &Transaction<'_>,
        case_id: &CaseId,
    ) -> KernelResult<(Option<Blake3Hash>, Option<Blake3Hash>)> {
        let result: Option<(Vec<u8>, Vec<u8>)> = tx
            .query_row(
                "SELECT event_hash, chain_head_hash FROM case_event_log
                 WHERE case_id = ?
                 ORDER BY recorded_at DESC, event_id DESC
                 LIMIT 1",
                [case_id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

        match result {
            Some((event_hash_bytes, chain_head_bytes)) => {
                let mut event_hash = [0u8; 32];
                let mut chain_head = [0u8; 32];
                event_hash.copy_from_slice(&event_hash_bytes);
                chain_head.copy_from_slice(&chain_head_bytes);
                Ok((
                    Some(Blake3Hash::from_bytes(event_hash)),
                    Some(Blake3Hash::from_bytes(chain_head)),
                ))
            }
            None => Ok((None, None)),
        }
    }

    /// Compute event hash with domain separation.
    fn compute_event_hash(
        event_id: &EventId,
        case_id: &CaseId,
        actor_id: &ActorId,
        device_id: &DeviceId,
        recorded_at: &Timestamp,
        prev_event_hash: Option<&Blake3Hash>,
        payload_bytes: &[u8],
    ) -> Blake3Hash {
        let mut hasher = blake3::Hasher::new();
        hasher.update(domain::EVENT);

        // Include all fields that define the event
        hasher.update(event_id.to_string().as_bytes());
        hasher.update(case_id.to_string().as_bytes());
        hasher.update(actor_id.to_string().as_bytes());
        hasher.update(device_id.to_string().as_bytes());
        hasher.update(recorded_at.to_rfc3339().as_bytes());

        // Include prev_event_hash (or empty marker)
        if let Some(prev) = prev_event_hash {
            hasher.update(prev.as_bytes());
        } else {
            hasher.update(&[0u8; 32]); // Genesis marker
        }

        // Include payload length prefix for unambiguous parsing
        let len = payload_bytes.len() as u64;
        hasher.update(&len.to_le_bytes());
        hasher.update(payload_bytes);

        Blake3Hash::from_bytes(*hasher.finalize().as_bytes())
    }

    /// Compute chain head hash.
    fn compute_chain_head(
        event_hash: &Blake3Hash,
        prev_chain_head: Option<&Blake3Hash>,
    ) -> Blake3Hash {
        let mut hasher = blake3::Hasher::new();
        hasher.update(domain::EVENT);
        hasher.update(b"chain_head:");
        hasher.update(event_hash.as_bytes());

        if let Some(prev) = prev_chain_head {
            hasher.update(prev.as_bytes());
        } else {
            hasher.update(&[0u8; 32]); // Genesis marker
        }

        Blake3Hash::from_bytes(*hasher.finalize().as_bytes())
    }
}

/// Extension trait for optional query results.
trait OptionalExt<T> {
    fn optional(self) -> Result<Option<T>, rusqlite::Error>;
}

impl<T> OptionalExt<T> for Result<T, rusqlite::Error> {
    fn optional(self) -> Result<Option<T>, rusqlite::Error> {
        match self {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_hash_determinism() {
        let event_id = EventId::new();
        let case_id = CaseId::new();
        let actor_id = ActorId::new();
        let device_id = DeviceId::new();
        let recorded_at = Timestamp::now();
        let payload = b"test payload";

        let h1 = EventAppender::compute_event_hash(
            &event_id,
            &case_id,
            &actor_id,
            &device_id,
            &recorded_at,
            None,
            payload,
        );
        let h2 = EventAppender::compute_event_hash(
            &event_id,
            &case_id,
            &actor_id,
            &device_id,
            &recorded_at,
            None,
            payload,
        );

        assert_eq!(h1, h2);
    }

    #[test]
    fn test_chain_head_links() {
        let event1 = Blake3Hash::hash(b"event1");
        let event2 = Blake3Hash::hash(b"event2");

        let head1 = EventAppender::compute_chain_head(&event1, None);
        let head2 = EventAppender::compute_chain_head(&event2, Some(&head1));

        // Chain heads should be different
        assert_ne!(head1, head2);

        // Same inputs should produce same output
        let head2_again = EventAppender::compute_chain_head(&event2, Some(&head1));
        assert_eq!(head2, head2_again);
    }
}
