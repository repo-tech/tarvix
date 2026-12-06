//! TARVIX Dependency Injection — container with singleton, request-scoped,
//! and transient providers.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tarvix_core::TarvixResult;

/// Provider scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Singleton,
    RequestScoped,
    Transient,
}

/// The DI container.
#[derive(Debug, Default)]
pub struct Container {
    providers: RwLock<HashMap<String, (Scope, Arc<dyn std::any::Any + Send + Sync>)>>,
}

impl Container {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<T: std::any::Any + Send + Sync>(
        &self,
        name: &str,
        scope: Scope,
        value: T,
    ) -> TarvixResult<()> {
        let mut p = self.providers.write().unwrap();
        p.insert(name.to_string(), (scope, Arc::new(value)));
        Ok(())
    }

    pub fn resolve<T: std::any::Any + Send + Sync>(&self, name: &str) -> Option<Arc<T>> {
        let p = self.providers.read().unwrap();
        p.get(name)
            .and_then(|(_, v)| v.clone().downcast::<T>().ok())
    }
}
