//! Core traits for TARVIX.
//!
//! These traits define the extension points of the framework. Implementations
//! live in their respective crates (e.g., the HTTP engine, the ORM, the DI
//! container).

use crate::TarvixResult;
use async_trait::async_trait;

/// A middleware that can process requests and responses.
///
/// Middleware runs in the Rust layer, before and after the Python handler.
/// Implementations must be `Send + Sync` because they may be shared across
/// Tokio worker threads.
#[async_trait]
pub trait Middleware: Send + Sync {
    /// Process the request before the handler runs.
    async fn before_request(&self, ctx: &mut MiddlewareContext) -> TarvixResult<()>;

    /// Process the response after the handler runs.
    async fn after_request(
        &self,
        ctx: &mut MiddlewareContext,
        response: Response,
    ) -> TarvixResult<Response>;
}

/// Context passed to middleware during request processing.
#[derive(Debug, Clone)]
pub struct MiddlewareContext {
    pub request_id: uuid::Uuid,
    pub path: String,
    pub method: crate::http::Method,
}

/// A Rust-native response.
#[derive(Debug, Clone)]
pub struct Response {
    pub status: crate::http::StatusCode,
    pub headers: std::collections::HashMap<String, String>,
    pub body: bytes::Bytes,
}

impl Response {
    pub fn ok(body: impl Into<bytes::Bytes>) -> Self {
        Self {
            status: crate::http::StatusCode::OK,
            headers: std::collections::HashMap::new(),
            body: body.into(),
        }
    }

    pub fn json(body: impl Into<bytes::Bytes>) -> Self {
        let mut headers = std::collections::HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        Self {
            status: crate::http::StatusCode::OK,
            headers,
            body: body.into(),
        }
    }
}

/// A handler that can be invoked by the framework.
///
/// Handlers may be Rust-native or Python-backed. Python-backed handlers
/// acquire the GIL to execute application code.
#[async_trait]
pub trait Handler: Send + Sync {
    async fn call(&self, input: HandlerInput) -> TarvixResult<HandlerOutput>;
}

/// Input to a handler.
#[derive(Debug, Clone)]
pub struct HandlerInput {
    pub path_params: std::collections::HashMap<String, String>,
    pub query_params: std::collections::HashMap<String, Vec<String>>,
    pub body: Option<bytes::Bytes>,
}

/// Output from a handler.
#[derive(Debug, Clone)]
pub struct HandlerOutput {
    pub status: crate::http::StatusCode,
    pub body: bytes::Bytes,
}
