//! TARVIX Validation — Schema interpreter.
//!
//! Validates Rust-native data against compiled schemas. This is an
//! interpreter-based validator; code generation is investigated after
//! benchmarking.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod validate;

use serde_json::Value;
use tarvix_core::TarvixResult;
use tarvix_schema::Schema;

/// A validation error with path context.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationError {
    pub path: String,
    pub message: String,
}

/// Result of validation: either the validated value or a list of errors.
pub struct ValidationOutput {
    pub value: Value,
    pub errors: Vec<ValidationError>,
}

/// The schema interpreter. Walks the schema tree and validates data.
pub struct Validator;

impl Validator {
    /// Validate a JSON value against a schema.
    pub fn validate(schema: &Schema, value: &Value) -> ValidationOutput {
        let mut errors = Vec::new();
        let validated = Self::validate_node(&schema.root, value, "$", &mut errors);
        ValidationOutput {
            value: validated,
            errors,
        }
    }
}
