//! TARVIX Schema — Schema representation and compilation.
//!
//! Inspects Python type annotations at application startup and compiles them
//! into reusable Rust validation schemas. This is a schema interpreter;
//! specialized validators and code generation are investigated after
//! benchmarking.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use tarvix_core::types::SchemaId;
use tarvix_core::TarvixResult;

/// A compiled schema, reusable across requests.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    pub id: SchemaId,
    pub root: SchemaNode,
}

/// A node in the schema tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum SchemaNode {
    Any,
    Null,
    Bool,
    Integer,
    Float,
    String(StringConstraints),
    List(Box<SchemaNode>),
    Dict(Box<SchemaNode>),
    Optional(Box<SchemaNode>),
    Union(Vec<SchemaNode>),
    Enum(Vec<String>),
    Literal(Vec<serde_json::Value>),
    Object(IndexMap<String, SchemaNode>),
}

/// Constraints for string fields.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StringConstraints {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub pattern: Option<String>,
    pub format: Option<String>,
}

/// A compiled schema registry, immutable after startup.
#[derive(Debug, Default)]
pub struct SchemaRegistry {
    schemas: IndexMap<SchemaId, Schema>,
}

impl SchemaRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, schema: Schema) {
        self.schemas.insert(schema.id, schema);
    }

    pub fn get(&self, id: SchemaId) -> Option<&Schema> {
        self.schemas.get(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Schema> {
        self.schemas.values()
    }
}

/// Build a schema from Python type annotations (called at startup).
pub fn build_schema_from_annotations(_annotations: &[(String, String)]) -> TarvixResult<Schema> {
    // Placeholder: the actual Python annotation inspection happens in
    // tarvix-python via PyO3. This function is the Rust-side schema builder.
    Ok(Schema {
        id: Default::default(),
        root: SchemaNode::Any,
    })
}
