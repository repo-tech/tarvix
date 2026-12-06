//! TARVIX Serialization — Rust-native response serialization.
//!
//! Serializes Rust-native data structures to JSON using compiled schemas.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use serde_json::Value;
use tarvix_core::TarvixResult;
use tarvix_schema::Schema;

/// Serialize a value to JSON bytes using a schema.
pub fn serialize(schema: &Schema, value: &Value) -> TarvixResult<Vec<u8>> {
    let _ = schema;
    serde_json::to_vec(value).map_err(|e| tarvix_core::TarvixError::Serialization(e.to_string()))
}
