//! Event types and payloads for the append-only event log.

use crate::{
    ActorId, Blake3Hash, CaseId, DeviceId, Ed25519Signature, EventId, ObjectId, SigningKeyId,
    TenantId, Timestamp, VersionId,
};
use serde::{Deserialize, Serialize};

/// Event types (fixed allowlist per DB design).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum EventType {
    CaseCreated,
    CaseRenamed,
    StatusChanged,
    NoteAdded,
    NoteCorrected,
    ObjectAdded,
    ObjectReplaced,
    EvidenceMetadataRecorded,
    CommunicationRecorded,
    MilestoneRecorded,
    VersionCreated,
    ReleaseRecorded,
    ExportRequested,
    ExportGenerated,
    #[serde(rename = "AI_ObservationAdded")]
    AiObservationAdded,
    #[serde(rename = "AI_NoteDictionaryAdded")]
    AiNoteDictionaryAdded,
    #[serde(rename = "AI_DecisionDictionaryAdded")]
    AiDecisionDictionaryAdded,
    #[serde(rename = "AI_ExplanationProvided")]
    AiExplanationProvided,
}

impl EventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CaseCreated => "CaseCreated",
            Self::CaseRenamed => "CaseRenamed",
            Self::StatusChanged => "StatusChanged",
            Self::NoteAdded => "NoteAdded",
            Self::NoteCorrected => "NoteCorrected",
            Self::ObjectAdded => "ObjectAdded",
            Self::ObjectReplaced => "ObjectReplaced",
            Self::EvidenceMetadataRecorded => "EvidenceMetadataRecorded",
            Self::CommunicationRecorded => "CommunicationRecorded",
            Self::MilestoneRecorded => "MilestoneRecorded",
            Self::VersionCreated => "VersionCreated",
            Self::ReleaseRecorded => "ReleaseRecorded",
            Self::ExportRequested => "ExportRequested",
            Self::ExportGenerated => "ExportGenerated",
            Self::AiObservationAdded => "AI_ObservationAdded",
            Self::AiNoteDictionaryAdded => "AI_NoteDictionaryAdded",
            Self::AiDecisionDictionaryAdded => "AI_DecisionDictionaryAdded",
            Self::AiExplanationProvided => "AI_ExplanationProvided",
        }
    }
}

impl std::fmt::Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Event payload variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EventPayload {
    CaseCreated {
        title: String,
        category: String,
        status: String,
    },
    CaseRenamed {
        old_title: String,
        new_title: String,
    },
    StatusChanged {
        old_status: String,
        new_status: String,
    },
    NoteAdded {
        title: String,
        body: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurred_at: Option<Timestamp>,
    },
    NoteCorrected {
        original_event_id: EventId,
        title: String,
        body: String,
        correction_reason: String,
    },
    ObjectAdded {
        object_id: ObjectId,
        canonical_name: String,
        content_hash: Blake3Hash,
        mime_type: String,
        byte_size: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        folder_path: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurred_at: Option<Timestamp>,
    },
    ObjectReplaced {
        original_object_id: ObjectId,
        new_object_id: ObjectId,
        canonical_name: String,
        content_hash: Blake3Hash,
        mime_type: String,
        byte_size: u64,
        replacement_reason: String,
    },
    EvidenceMetadataRecorded {
        object_id: ObjectId,
        canonical_name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        folder_path: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurred_at: Option<Timestamp>,
        collected_by: String,
        location: String,
        preservation: String,
        description: String,
    },
    CommunicationRecorded {
        channel: String,
        participants: Vec<String>,
        summary: String,
        occurred_at: Timestamp,
    },
    MilestoneRecorded {
        title: String,
        outcome: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurred_at: Option<Timestamp>,
    },
    VersionCreated {
        version_id: VersionId,
        parent_version_id: Option<VersionId>,
        snapshot_hash: Blake3Hash,
        chain_head_hash: Blake3Hash,
        purpose: String,
        message: String,
    },
    ReleaseRecorded {
        version_id: VersionId,
        export_seal: Blake3Hash,
        recipient: String,
        method: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reference: Option<String>,
    },
    ExportRequested {
        version_id: VersionId,
        export_profile: String,
    },
    ExportGenerated {
        version_id: VersionId,
        export_profile: String,
        seal_hash: Blake3Hash,
        export_path: String,
    },
    #[serde(rename = "AI_ObservationAdded")]
    AiObservationAdded {
        observation: String,
        evidence_refs: Vec<EventId>,
        confidence: f64,
    },
    #[serde(rename = "AI_NoteDictionaryAdded")]
    AiNoteDictionaryAdded {
        dictionary_key: String,
        value: String,
        evidence_refs: Vec<EventId>,
    },
    #[serde(rename = "AI_DecisionDictionaryAdded")]
    AiDecisionDictionaryAdded {
        decision_key: String,
        value: String,
        evidence_refs: Vec<EventId>,
        rationale: String,
    },
    #[serde(rename = "AI_ExplanationProvided")]
    AiExplanationProvided {
        question: String,
        explanation: String,
        evidence_refs: Vec<EventId>,
    },
}

impl EventPayload {
    pub fn event_type(&self) -> EventType {
        match self {
            Self::CaseCreated { .. } => EventType::CaseCreated,
            Self::CaseRenamed { .. } => EventType::CaseRenamed,
            Self::StatusChanged { .. } => EventType::StatusChanged,
            Self::NoteAdded { .. } => EventType::NoteAdded,
            Self::NoteCorrected { .. } => EventType::NoteCorrected,
            Self::ObjectAdded { .. } => EventType::ObjectAdded,
            Self::ObjectReplaced { .. } => EventType::ObjectReplaced,
            Self::EvidenceMetadataRecorded { .. } => EventType::EvidenceMetadataRecorded,
            Self::CommunicationRecorded { .. } => EventType::CommunicationRecorded,
            Self::MilestoneRecorded { .. } => EventType::MilestoneRecorded,
            Self::VersionCreated { .. } => EventType::VersionCreated,
            Self::ReleaseRecorded { .. } => EventType::ReleaseRecorded,
            Self::ExportRequested { .. } => EventType::ExportRequested,
            Self::ExportGenerated { .. } => EventType::ExportGenerated,
            Self::AiObservationAdded { .. } => EventType::AiObservationAdded,
            Self::AiNoteDictionaryAdded { .. } => EventType::AiNoteDictionaryAdded,
            Self::AiDecisionDictionaryAdded { .. } => EventType::AiDecisionDictionaryAdded,
            Self::AiExplanationProvided { .. } => EventType::AiExplanationProvided,
        }
    }
}

/// A complete event record as stored in the database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub event_id: EventId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub actor_id: ActorId,
    pub device_id: DeviceId,
    pub event_type: EventType,
    pub payload: EventPayload,
    pub payload_schema_version: u32,
    pub recorded_at: Timestamp,
    pub prev_event_hash: Option<Blake3Hash>,
    pub event_hash: Blake3Hash,
    pub chain_head_hash: Blake3Hash,
    pub signing_key_id: Option<SigningKeyId>,
    pub signature: Option<Ed25519Signature>,
}

/// Payload schema version (increment on breaking changes).
pub const PAYLOAD_SCHEMA_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_type_serialization() {
        let et = EventType::CaseCreated;
        let json = serde_json::to_string(&et).unwrap();
        assert_eq!(json, r#""CaseCreated""#);

        let et = EventType::AiObservationAdded;
        let json = serde_json::to_string(&et).unwrap();
        assert_eq!(json, r#""AI_ObservationAdded""#);
    }

    #[test]
    fn test_payload_event_type() {
        let payload = EventPayload::CaseCreated {
            title: "Test".into(),
            category: "incident".into(),
            status: "open".into(),
        };
        assert_eq!(payload.event_type(), EventType::CaseCreated);
    }
}
