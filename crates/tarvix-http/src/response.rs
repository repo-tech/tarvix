//! Rust-native response construction.

use std::collections::HashMap;

use bytes::Bytes;
use tarvix_core::http::StatusCode;

/// A Rust-native HTTP response.
#[derive(Debug, Clone)]
pub struct Response {
    pub status: StatusCode,
    pub headers: HashMap<String, String>,
    pub body: Bytes,
}

impl Response {
    pub fn ok() -> Self {
        Self {
            status: StatusCode::OK,
            headers: HashMap::new(),
            body: Bytes::new(),
        }
    }

    pub fn json(body: impl Into<Bytes>) -> Self {
        let mut headers = HashMap::new();
        headers.insert("content-type".to_string(), "application/json".to_string());
        Self {
            status: StatusCode::OK,
            headers,
            body: body.into(),
        }
    }
}
