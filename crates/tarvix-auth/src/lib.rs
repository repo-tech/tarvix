//! TARVIX Auth — JWT, sessions, and authentication guards.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use tarvix_core::TarvixResult;

/// JWT token manager.
pub struct AuthManager;

impl AuthManager {
    pub fn new() -> Self {
        Self
    }

    pub fn issue_token(&self) -> TarvixResult<String> {
        Err(tarvix_core::TarvixError::Auth(
            "not implemented".to_string(),
        ))
    }
}
