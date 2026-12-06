//! TARVIX Migration — schema diff and migration generation.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use tarvix_core::TarvixResult;

/// Migration plan representation.
#[derive(Debug, Clone)]
pub struct MigrationPlan {
    pub id: String,
    pub sql: String,
}

/// Migration engine.
pub struct MigrationEngine;

impl MigrationEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn generate_plan(&self) -> TarvixResult<MigrationPlan> {
        Err(tarvix_core::TarvixError::Migration(
            "not implemented".to_string(),
        ))
    }
}
