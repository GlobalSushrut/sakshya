//! ULID-based identifiers for all domain entities.

use serde::{Deserialize, Serialize};
use std::fmt;
use ulid::Ulid;

macro_rules! define_id {
    ($name:ident, $prefix:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Ulid);

        impl $name {
            pub fn new() -> Self {
                Self(Ulid::new())
            }

            pub fn from_ulid(ulid: Ulid) -> Self {
                Self(ulid)
            }

            pub fn as_ulid(&self) -> Ulid {
                self.0
            }

            pub fn to_string(&self) -> String {
                format!("{}_{}", $prefix, self.0.to_string())
            }

            pub fn parse(s: &str) -> Result<Self, IdParseError> {
                let expected_prefix = concat!($prefix, "_");
                if !s.starts_with(expected_prefix) {
                    return Err(IdParseError::InvalidPrefix {
                        expected: $prefix.to_string(),
                        got: s.to_string(),
                    });
                }
                let ulid_part = &s[expected_prefix.len()..];
                let ulid = Ulid::from_string(ulid_part).map_err(|e| IdParseError::InvalidUlid {
                    input: ulid_part.to_string(),
                    source: e.to_string(),
                })?;
                Ok(Self(ulid))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}_{}", $prefix, self.0)
            }
        }

        impl AsRef<Ulid> for $name {
            fn as_ref(&self) -> &Ulid {
                &self.0
            }
        }
    };
}

#[derive(Debug)]
pub enum IdParseError {
    InvalidPrefix { expected: String, got: String },
    InvalidUlid { input: String, source: String },
}

impl std::fmt::Display for IdParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPrefix { expected, got } => {
                write!(f, "invalid prefix: expected '{}', got '{}'", expected, got)
            }
            Self::InvalidUlid { input, source } => {
                write!(f, "invalid ULID '{}': {}", input, source)
            }
        }
    }
}

impl std::error::Error for IdParseError {}

define_id!(TenantId, "ten");
define_id!(CaseId, "cas");
define_id!(EventId, "evt");
define_id!(ActorId, "act");
define_id!(DeviceId, "dev");
define_id!(ObjectId, "obj");
define_id!(VersionId, "ver");
define_id!(SigningKeyId, "key");
define_id!(ExportId, "exp");
define_id!(ReleaseId, "rel");
define_id!(VerificationId, "vrf");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_case_id_roundtrip() {
        let id = CaseId::new();
        let s = id.to_string();
        assert!(s.starts_with("cas_"));
        let parsed = CaseId::parse(&s).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_event_id_display() {
        let id = EventId::new();
        let display = format!("{}", id);
        assert!(display.starts_with("evt_"));
    }

    #[test]
    fn test_invalid_prefix() {
        let result = CaseId::parse("evt_01ARZ3NDEKTSV4RRFFQ69G5FAV");
        assert!(matches!(result, Err(IdParseError::InvalidPrefix { .. })));
    }
}
