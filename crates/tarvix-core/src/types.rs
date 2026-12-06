//! Identifier types used across the framework.
//!
//! These are strongly typed IDs for routes, middleware, handlers, schemas, and
//! other entities. They are used in the execution plan and registry to avoid
//! primitive obsession and to make dependency wiring explicit.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A unique identifier for a registered route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct RouteId(pub Uuid);

impl RouteId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl std::fmt::Display for RouteId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "route:{}", self.0)
    }
}

/// A unique identifier for a registered middleware.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct MiddlewareId(pub Uuid);

impl MiddlewareId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// A unique identifier for a registered handler (Python callable).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct HandlerId(pub Uuid);

impl HandlerId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// A unique identifier for a compiled validation/serialization schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct SchemaId(pub Uuid);

impl SchemaId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}
