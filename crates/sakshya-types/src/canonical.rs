//! Canonical JSON (RFC 8785) serialization.
//!
//! Ensures deterministic JSON output for hashing:
//! - Keys sorted lexicographically
//! - No whitespace
//! - Numbers in shortest form
//! - Unicode escapes normalized

use serde::Serialize;
use serde_json::Value;

/// Wrapper for canonical JSON serialization.
#[derive(Debug, Clone)]
pub struct CanonicalJson(Vec<u8>);

impl CanonicalJson {
    /// Serialize a value to canonical JSON bytes.
    pub fn serialize<T: Serialize>(value: &T) -> Result<Self, serde_json::Error> {
        let json_value = serde_json::to_value(value)?;
        let canonical = canonicalize_value(&json_value);
        let bytes = serde_json::to_vec(&canonical)?;
        Ok(Self(bytes))
    }

    /// Get the canonical JSON bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Get as UTF-8 string.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("canonical JSON is always valid UTF-8")
    }

    /// Into owned bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl AsRef<[u8]> for CanonicalJson {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// Recursively canonicalize a JSON value.
fn canonicalize_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted: Vec<_> = map.iter().collect();
            sorted.sort_by(|(a, _), (b, _)| a.cmp(b));
            let canonical_map: serde_json::Map<String, Value> = sorted
                .into_iter()
                .map(|(k, v)| (k.clone(), canonicalize_value(v)))
                .collect();
            Value::Object(canonical_map)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(canonicalize_value).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_key_sorting() {
        let value = json!({
            "z": 1,
            "a": 2,
            "m": 3
        });
        let canonical = CanonicalJson::serialize(&value).unwrap();
        assert_eq!(canonical.as_str(), r#"{"a":2,"m":3,"z":1}"#);
    }

    #[test]
    fn test_nested_sorting() {
        let value = json!({
            "outer": {
                "z": 1,
                "a": 2
            }
        });
        let canonical = CanonicalJson::serialize(&value).unwrap();
        assert_eq!(canonical.as_str(), r#"{"outer":{"a":2,"z":1}}"#);
    }

    #[test]
    fn test_array_order_preserved() {
        let value = json!([3, 1, 2]);
        let canonical = CanonicalJson::serialize(&value).unwrap();
        assert_eq!(canonical.as_str(), "[3,1,2]");
    }

    #[test]
    fn test_deterministic() {
        let value = json!({
            "b": {"y": 1, "x": 2},
            "a": [1, 2, 3]
        });
        let c1 = CanonicalJson::serialize(&value).unwrap();
        let c2 = CanonicalJson::serialize(&value).unwrap();
        assert_eq!(c1.as_bytes(), c2.as_bytes());
    }
}
