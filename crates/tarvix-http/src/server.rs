//! Axum integration for the TARVIX HTTP server.

use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    response::Response,
    Router as AxumRouter,
};
use tarvix_core::http::Method;
use tarvix_router::Router as TarvixRouter;
use tracing::debug;

/// Axum application state holding the router.
#[derive(Clone)]
pub struct AppState {
    pub router: Arc<TarvixRouter>,
}

/// Fallback handler that routes all requests through the TARVIX router.
pub async fn fallback_handler(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Result<Response, StatusCode> {
    let method = match req.method().as_str() {
        "GET" => Method::Get,
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "DELETE" => Method::Delete,
        "PATCH" => Method::Patch,
        "HEAD" => Method::Head,
        "OPTIONS" => Method::Options,
        "TRACE" => Method::Trace,
        "CONNECT" => Method::Connect,
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    let path = req.uri().path().to_string();

    let (entry, _params) = match state.router.lookup(method, &path) {
        Some(r) => r,
        None => return Err(StatusCode::NOT_FOUND),
    };

    debug!(
        "Matched route {} {} -> handler {}",
        method, path, entry.handler_id.0
    );

    // TODO: Invoke Python handler via tarvix-python bridge.
    // For MVP, return a placeholder response.
    let body = format!(
        "{{ \"route\": \"{}\", \"handler_id\": \"{}\" }}",
        path, entry.handler_id.0
    );

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap())
}

/// Build an Axum router from the TARVIX router.
pub fn build_router(router: Arc<TarvixRouter>) -> AxumRouter<AppState> {
    AxumRouter::new()
        .route("/", axum::routing::get(fallback_handler))
        .with_state(AppState { router })
}
