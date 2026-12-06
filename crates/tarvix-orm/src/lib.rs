//! TARVIX ORM — Django-inspired ORM on top of SQLx.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use async_trait::async_trait;
use tarvix_core::TarvixResult;

/// A model registry entry.
#[derive(Debug, Clone)]
pub struct ModelRegistry;

impl ModelRegistry {
    pub fn new() -> Self {
        Self
    }
}

/// Base model trait.
#[async_trait]
pub trait Model: Send + Sync {
    async fn save(&self) -> TarvixResult<()>;
    async fn delete(&self) -> TarvixResult<()>;
}
