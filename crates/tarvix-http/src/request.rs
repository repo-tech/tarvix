//! Rust-native request parsing (headers, query, path, cookies).
//!
//! Uses `Bytes`/`BytesMut` for zero-copy buffer handling where possible.

use std::collections::HashMap;

use tarvix_core::http::Method;

/// Extracted request components.
#[derive(Debug, Clone)]
pub struct RequestParts {
    pub method: Method,
    pub path: String,
    pub query: HashMap<String, Vec<String>>,
    pub headers: HashMap<String, String>,
    pub cookies: HashMap<String, String>,
    pub body: Option<bytes::Bytes>,
}

impl RequestParts {
    pub fn new() -> Self {
        Self {
            method: Method::Get,
            path: String::new(),
            query: HashMap::new(),
            headers: HashMap::new(),
            cookies: HashMap::new(),
            body: None,
        }
    }
}
