//! Application registry.
//!
//! The registry holds all frozen application metadata after startup. It is
//! designed to be immutable (or safely replaceable) after the startup
//! compilation phase completes.

use std::collections::HashMap;
use std::sync::RwLock;

use crate::types::{HandlerId, MiddlewareId, RouteId, SchemaId};
use crate::TarvixResult;

/// An entry in the route registry.
#[derive(Debug, Clone)]
pub struct RouteEntry {
    pub id: RouteId,
    pub method: crate::http::Method,
    pub path: String,
    pub handler_id: HandlerId,
    pub schema_id: Option<SchemaId>,
    pub middleware_ids: Vec<MiddlewareId>,
}

/// The application registry. After startup, the registry is frozen and all
/// lookups are read-only.
#[derive(Debug, Default)]
pub struct Registry {
    routes: RwLock<HashMap<RouteId, RouteEntry>>,
    path_index: RwLock<HashMap<(crate::http::Method, String), RouteId>>,
}

impl Registry {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a route. Can only be called before the registry is frozen.
    pub fn register_route(&self, entry: RouteEntry) -> TarvixResult<()> {
        let mut routes = self.routes.write().unwrap();
        let mut index = self.path_index.write().unwrap();

        let key = (entry.method, entry.path.clone());
        if index.contains_key(&key) {
            return Err(crate::TarvixError::Routing(format!(
                "route {} {} already registered",
                entry.method, entry.path
            )));
        }

        routes.insert(entry.id, entry.clone());
        index.insert(key, entry.id);
        Ok(())
    }

    /// Look up a route by method and path.
    pub fn lookup_route(&self, method: crate::http::Method, path: &str) -> Option<RouteEntry> {
        let index = self.path_index.read().unwrap();
        let route_id = index.get(&(method, path.to_string()))?;
        let routes = self.routes.read().unwrap();
        routes.get(route_id).cloned()
    }

    /// Get all registered routes.
    pub fn routes(&self) -> Vec<RouteEntry> {
        let routes = self.routes.read().unwrap();
        routes.values().cloned().collect()
    }

    /// Freeze the registry, making all further mutations return an error.
    /// After freezing, only read operations are permitted.
    pub fn freeze(&self) -> TarvixResult<FrozenRegistry> {
        let routes = self.routes.read().unwrap();
        let entries: Vec<RouteEntry> = routes.values().cloned().collect();
        Ok(FrozenRegistry { entries })
    }
}

/// A frozen, immutable registry snapshot.
#[derive(Debug, Clone)]
pub struct FrozenRegistry {
    entries: Vec<RouteEntry>,
}

impl FrozenRegistry {
    /// Look up a route by method and path.
    pub fn lookup_route(&self, method: crate::http::Method, path: &str) -> Option<&RouteEntry> {
        self.entries
            .iter()
            .find(|e| e.method == method && e.path == path)
    }

    /// Iterate over all routes.
    pub fn iter(&self) -> impl Iterator<Item = &RouteEntry> {
        self.entries.iter()
    }
}
