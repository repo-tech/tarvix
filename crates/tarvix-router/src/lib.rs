//! TARVIX Router — high-performance router.
//!
//! Routes are registered at application startup and looked up by method+path.
//! Uses a HashMap for O(1) exact-path lookup. Parameterized route support
//! (e.g. /users/{user_id}) is planned for a future version using matchit.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::RwLock;

use tarvix_core::{
    http::Method,
    types::{HandlerId, MiddlewareId, RouteId},
    TarvixError, TarvixResult,
};

/// A compiled route pattern.
#[derive(Debug, Clone)]
pub struct RoutePattern {
    pub id: RouteId,
    pub method: Method,
    pub path: String,
    pub handler_id: HandlerId,
    pub middleware_ids: Vec<MiddlewareId>,
}

/// Extracted path parameters from a matched route.
#[derive(Debug, Clone, Default)]
pub struct PathParams {
    pub params: HashMap<String, String>,
}

/// Internal entry stored in the router.
#[derive(Debug, Clone)]
pub struct RouteEntry {
    pub id: RouteId,
    pub method: Method,
    pub handler_id: HandlerId,
    pub middleware_ids: Vec<MiddlewareId>,
    pub path: String,
}

/// The router. Uses a HashMap keyed by (method, path) for O(1) lookup.
#[derive(Debug, Default)]
pub struct Router {
    routes: RwLock<HashMap<(Method, String), RouteEntry>>,
}

impl Router {
    /// Create a new empty router.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a route. Returns an error if a duplicate route for the same
    /// method+path is registered.
    pub fn register(&self, route: RoutePattern) -> TarvixResult<()> {
        let mut routes = self.routes.write().unwrap();

        let entry = RouteEntry {
            id: route.id,
            method: route.method,
            handler_id: route.handler_id,
            middleware_ids: route.middleware_ids.clone(),
            path: route.path.clone(),
        };

        let key = (route.method, route.path.clone());
        if routes.contains_key(&key) {
            return Err(TarvixError::Routing(format!(
                "duplicate route {} {}",
                route.method, route.path
            )));
        }

        tracing::debug!(
            "Registered route {} {} -> handler {}",
            route.method,
            route.path,
            route.handler_id.0
        );

        routes.insert(key, entry);
        Ok(())
    }

    /// Look up a route by method and path. Returns the matched entry and
    /// extracted path parameters (empty for exact match).
    pub fn lookup(&self, method: Method, path: &str) -> Option<(RouteEntry, PathParams)> {
        let routes = self.routes.read().unwrap();
        let entry = routes.get(&(method, path.to_string()))?;
        Some((entry.clone(), PathParams::default()))
    }

    /// Return all registered routes (for OpenAPI/introspection).
    pub fn routes(&self) -> Vec<RoutePattern> {
        let routes = self.routes.read().unwrap();
        routes
            .values()
            .map(|e| RoutePattern {
                id: e.id,
                method: e.method,
                path: e.path.clone(),
                handler_id: e.handler_id,
                middleware_ids: e.middleware_ids.clone(),
            })
            .collect()
    }
}

impl Default for RoutePattern {
    fn default() -> Self {
        unreachable!("RoutePattern must be constructed explicitly")
    }
}
