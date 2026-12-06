//! TARVIX Database — SQLx-based database abstraction.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use sqlx::Pool;
use tarvix_core::TarvixResult;

/// Database connection pool manager.
pub struct Database {
    pools: std::collections::HashMap<String, Pool<sqlx::Any>>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            pools: std::collections::HashMap::new(),
        }
    }

    pub async fn connect(&mut self, url: &str) -> TarvixResult<()> {
        let pool = Pool::<sqlx::Any>::connect(url)
            .await
            .map_err(|e| tarvix_core::TarvixError::Database(e.to_string()))?;
        self.pools.insert(url.to_string(), pool);
        Ok(())
    }
}
