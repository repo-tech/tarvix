//! TARVIX Cache — caching layer with in-memory backend.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

/// A simple in-memory cache with TTL support.
#[derive(Debug, Default)]
pub struct Cache {
    entries: RwLock<HashMap<String, (Vec<u8>, Option<Instant>)>>,
}

impl Cache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, key: &str, value: Vec<u8>, ttl: Option<Duration>) {
        let expiry = ttl.map(|d| Instant::now() + d);
        self.entries
            .write()
            .unwrap()
            .insert(key.to_string(), (value, expiry));
    }

    pub fn get(&self, key: &str) -> Option<Vec<u8>> {
        let entries = self.entries.read().unwrap();
        let (value, expiry) = entries.get(key)?;
        if let Some(exp) = expiry {
            if Instant::now() > *exp {
                return None;
            }
        }
        Some(value.clone())
    }
}
