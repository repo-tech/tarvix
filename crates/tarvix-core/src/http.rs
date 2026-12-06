//! HTTP primitives shared across the framework.
//!
//! These are minimal Rust-native representations of HTTP methods and status
//! codes. They are used by the router, HTTP engine, and serialization layers
//! without pulling in Hyper or Axum types directly.

/// HTTP method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
    Trace,
    Connect,
}

impl Method {
    /// Returns the standard HTTP method string.
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
            Method::Patch => "PATCH",
            Method::Head => "HEAD",
            Method::Options => "OPTIONS",
            Method::Trace => "TRACE",
            Method::Connect => "CONNECT",
        }
    }
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// HTTP status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct StatusCode(u16);

impl StatusCode {
    /// Create a new status code. Returns `None` if the code is not a valid
    /// HTTP status code (100–599).
    pub fn from_u16(code: u16) -> Option<Self> {
        if (100..=599).contains(&code) {
            Some(StatusCode(code))
        } else {
            None
        }
    }

    /// The numeric status code.
    pub fn as_u16(self) -> u16 {
        self.0
    }

    /// Whether this is a 1xx informational response.
    pub fn is_informational(self) -> bool {
        (100..=199).contains(&self.0)
    }

    /// Whether this is a 2xx success response.
    pub fn is_success(self) -> bool {
        (200..=299).contains(&self.0)
    }

    /// Whether this is a 3xx redirection.
    pub fn is_redirection(self) -> bool {
        (300..=399).contains(&self.0)
    }

    /// Whether this is a 4xx client error.
    pub fn is_client_error(self) -> bool {
        (400..=499).contains(&self.0)
    }

    /// Whether this is a 5xx server error.
    pub fn is_server_error(self) -> bool {
        (500..=599).contains(&self.0)
    }

    /// Whether this is a 4xx or 5xx error response.
    pub fn is_error(self) -> bool {
        self.is_client_error() || self.is_server_error()
    }
}

// Common status code constants.
impl StatusCode {
    pub const OK: StatusCode = StatusCode(200);
    pub const CREATED: StatusCode = StatusCode(201);
    pub const NO_CONTENT: StatusCode = StatusCode(204);
    pub const BAD_REQUEST: StatusCode = StatusCode(400);
    pub const UNAUTHORIZED: StatusCode = StatusCode(401);
    pub const FORBIDDEN: StatusCode = StatusCode(403);
    pub const NOT_FOUND: StatusCode = StatusCode(404);
    pub const INTERNAL_SERVER_ERROR: StatusCode = StatusCode(500);
    pub const NOT_IMPLEMENTED: StatusCode = StatusCode(501);
    pub const BAD_GATEWAY: StatusCode = StatusCode(502);
    pub const SERVICE_UNAVAILABLE: StatusCode = StatusCode(503);
}

impl std::fmt::Display for StatusCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u16> for StatusCode {
    fn from(code: u16) -> Self {
        StatusCode(code)
    }
}
