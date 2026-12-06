//! TARVIX Core — Foundational types, traits, and error definitions.
//!
//! This crate has no dependencies on other TARVIX crates. All other crates
//! depend on this one. It defines the shared vocabulary used across the
//! framework: error types, HTTP status codes, method types, route identifiers,
//! middleware identifiers, and core application traits.

#![warn(missing_docs)]
#![warn(missing_debug_implementations)]
#![forbid(unsafe_code)]

pub mod error;
pub mod http;
pub mod registry;
pub mod traits;
pub mod types;

/// Re-export commonly used types for convenience.
pub use error::{TarvixError, TarvixResult};
pub use http::{Method, StatusCode};
pub use registry::Registry;
pub use types::{HandlerId, MiddlewareId, RouteId, SchemaId};
