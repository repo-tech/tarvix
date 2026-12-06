//! TARVIX Security — password hashing and token utilities.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use password_hash::PasswordHash as PwHash;
use tarvix_core::TarvixResult;

/// Hash a password using Argon2id (random salt generated internally).
pub fn hash_password(password: &str) -> TarvixResult<String> {
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes())
        .map_err(|e| tarvix_core::TarvixError::Auth(e.to_string()))?;
    Ok(hash.to_string())
}

/// Verify a password against an Argon2 hash.
pub fn verify_password(password: &str, hash: &str) -> TarvixResult<bool> {
    let parsed_hash =
        PwHash::new(hash).map_err(|e| tarvix_core::TarvixError::Auth(e.to_string()))?;
    let argon2 = Argon2::default();
    Ok(argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}
