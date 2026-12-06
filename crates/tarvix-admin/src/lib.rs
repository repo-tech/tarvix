//! TARVIX Admin — admin panel backend.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use tarvix_core::TarvixResult;

/// Admin panel manager.
pub struct Admin;

impl Admin {
    pub fn new() -> Self {
        Self
    }

    pub fn register_model(&self) -> TarvixResult<()> {
        Err(tarvix_core::TarvixError::Auth(
            "not implemented".to_string(),
        ))
    }
}
