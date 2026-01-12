//! Event queries.

use crate::error::{KernelError, KernelResult};
use rusqlite::Connection;
use sakshya_types::{
    crypto::{Blake3Hash, Ed25519Signature},
    event::{Event, EventPayload, EventType},
    ActorId, CaseId, DeviceId, EventId, SigningKeyId, TenantId, Timestamp,
};

/// Get a single event by ID.
pub fn get_event(conn: &Connection, event_id: &EventId) -> KernelResult<Event> {
    let row = conn.query_row(
        "SELECT event_id, tenant_id, case_id, actor_id, device_id, event_type,
                payload_json, payload_schema_version, recorded_at,
                prev_event_hash, event_hash, chain_head_hash,
                signing_key_id, signature
         FROM case_event_log WHERE event_id = ?",
        [event_id.to_string()],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, i32>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, Option<Vec<u8>>>(9)?,
                row.get::<_, Vec<u8>>(10)?,
                row.get::<_, Vec<u8>>(11)?,
                row.get::<_, Option<String>>(12)?,
                row.get::<_, Option<Vec<u8>>>(13)?,
            ))
        },
    );

    match row {
        Ok(data) => parse_event_row(data),
        Err(rusqlite::Error::QueryReturnedNoRows) => Err(KernelError::EventNotFound(*event_id)),
        Err(e) => Err(e.into()),
    }
}

/// Get all events for a case, ordered by recorded_at.
pub fn get_events_for_case(conn: &Connection, case_id: &CaseId) -> KernelResult<Vec<Event>> {
    let mut stmt = conn.prepare(
        "SELECT event_id, tenant_id, case_id, actor_id, device_id, event_type,
                payload_json, payload_schema_version, recorded_at,
                prev_event_hash, event_hash, chain_head_hash,
                signing_key_id, signature
         FROM case_event_log WHERE case_id = ?
         ORDER BY recorded_at ASC, event_id ASC",
    )?;

    let rows = stmt.query_map([case_id.to_string()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, i32>(7)?,
            row.get::<_, String>(8)?,
            row.get::<_, Option<Vec<u8>>>(9)?,
            row.get::<_, Vec<u8>>(10)?,
            row.get::<_, Vec<u8>>(11)?,
            row.get::<_, Option<String>>(12)?,
            row.get::<_, Option<Vec<u8>>>(13)?,
        ))
    })?;

    let mut events = Vec::new();
    for row in rows {
        events.push(parse_event_row(row?)?);
    }

    Ok(events)
}

/// Get the current chain head for a case.
pub fn get_chain_head(conn: &Connection, case_id: &CaseId) -> KernelResult<Option<Blake3Hash>> {
    let result: Option<Vec<u8>> = conn
        .query_row(
            "SELECT chain_head_hash FROM case_event_log
             WHERE case_id = ?
             ORDER BY recorded_at DESC, event_id DESC
             LIMIT 1",
            [case_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match result {
        Some(bytes) => {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&bytes);
            Ok(Some(Blake3Hash::from_bytes(arr)))
        }
        None => Ok(None),
    }
}

type EventRowData = (
    String,         // event_id
    String,         // tenant_id
    String,         // case_id
    String,         // actor_id
    String,         // device_id
    String,         // event_type
    String,         // payload_json
    i32,            // payload_schema_version
    String,         // recorded_at
    Option<Vec<u8>>, // prev_event_hash
    Vec<u8>,        // event_hash
    Vec<u8>,        // chain_head_hash
    Option<String>, // signing_key_id
    Option<Vec<u8>>, // signature
);

fn parse_event_row(data: EventRowData) -> KernelResult<Event> {
    let (
        event_id_str,
        tenant_id_str,
        case_id_str,
        actor_id_str,
        device_id_str,
        event_type_str,
        payload_json,
        payload_schema_version,
        recorded_at_str,
        prev_event_hash_bytes,
        event_hash_bytes,
        chain_head_hash_bytes,
        signing_key_id_str,
        signature_bytes,
    ) = data;

    let event_id = EventId::parse(&event_id_str)
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;
    let tenant_id = TenantId::parse(&tenant_id_str)
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;
    let case_id = CaseId::parse(&case_id_str)
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;
    let actor_id = ActorId::parse(&actor_id_str)
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;
    let device_id = DeviceId::parse(&device_id_str)
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;

    let event_type: EventType = serde_json::from_str(&format!("\"{}\"", event_type_str))?;
    let payload: EventPayload = serde_json::from_str(&payload_json)?;

    let recorded_at = Timestamp::parse_rfc3339(&recorded_at_str)
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;

    let prev_event_hash = prev_event_hash_bytes.map(|bytes| {
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        Blake3Hash::from_bytes(arr)
    });

    let mut event_hash_arr = [0u8; 32];
    event_hash_arr.copy_from_slice(&event_hash_bytes);
    let event_hash = Blake3Hash::from_bytes(event_hash_arr);

    let mut chain_head_arr = [0u8; 32];
    chain_head_arr.copy_from_slice(&chain_head_hash_bytes);
    let chain_head_hash = Blake3Hash::from_bytes(chain_head_arr);

    let signing_key_id = signing_key_id_str
        .map(|s| SigningKeyId::parse(&s))
        .transpose()
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;

    let signature = signature_bytes
        .map(|bytes| {
            let mut arr = [0u8; 64];
            arr.copy_from_slice(&bytes);
            Ed25519Signature::from_bytes(&arr)
        })
        .transpose()
        .map_err(|e| KernelError::InvalidState(e.to_string()))?;

    Ok(Event {
        event_id,
        tenant_id,
        case_id,
        actor_id,
        device_id,
        event_type,
        payload,
        payload_schema_version: payload_schema_version as u32,
        recorded_at,
        prev_event_hash,
        event_hash,
        chain_head_hash,
        signing_key_id,
        signature,
    })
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
