//! TARVIX HTTP Engine — Hyper-based HTTP server with Axum integration.
//!
//! Provides HTTP/1.1 and HTTP/2 serving, keep-alive, request body limits,
//! timeouts, graceful shutdown, and middleware execution. The router resolves
//! route metadata before invoking Python handlers.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod server;
pub use server::AppState;
pub mod middleware;
pub mod request;
pub mod response;

use std::net::SocketAddr;
use std::sync::Arc;

use tarvix_core::{TarvixError, TarvixResult};
use tarvix_router::Router;
use tracing::info;

/// Configuration for the HTTP server.
#[derive(Debug, Clone)]
pub struct HttpServerConfig {
    pub bind_addr: SocketAddr,
    pub max_connections: usize,
    pub request_body_limit: usize,
    pub keep_alive_secs: u64,
    pub http2: bool,
}

impl Default for HttpServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "0.0.0.0:8000".parse().unwrap(),
            max_connections: 10_000,
            request_body_limit: 16 * 1024 * 1024,
            keep_alive_secs: 75,
            http2: true,
        }
    }
}

/// The HTTP server. Wraps Hyper and integrates with the TARVIX router.
pub struct HttpServer {
    config: HttpServerConfig,
    router: Arc<Router>,
}

impl HttpServer {
    /// Create a new HTTP server with the given config and router.
    pub fn new(config: HttpServerConfig, router: Arc<Router>) -> Self {
        Self { config, router }
    }

    /// Start serving HTTP requests. This blocks until the server shuts down.
    pub async fn serve(&self) -> TarvixResult<()> {
        info!(
            "Starting HTTP server on {} (HTTP/2: {})",
            self.config.bind_addr, self.config.http2
        );

        let listener = tokio::net::TcpListener::bind(self.config.bind_addr).await?;
        info!("HTTP server listening on {}", self.config.bind_addr);

        let router = Arc::clone(&self.router);

        loop {
            let (stream, _) = listener.accept().await?;
            let router = Arc::clone(&router);

            tokio::spawn(async move {
                let _ = router;
                let _ = stream;
                // TODO: Handle HTTP connection with hyper
            });
        }
    }
}
