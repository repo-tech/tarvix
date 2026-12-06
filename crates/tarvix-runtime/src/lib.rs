//! TARVIX Runtime — Tokio-based async runtime.
//!
//! Provides the Tokio runtime, worker pool management, bounded channels for
//! cross-runtime communication, and graceful shutdown coordination.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod shutdown;
pub mod worker;

use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

use tarvix_core::TarvixResult;

/// Configuration for the Tokio runtime.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub worker_threads: usize,
    pub max_connections: usize,
    pub request_body_limit: usize,
    pub keep_alive_secs: u64,
    pub read_timeout_secs: u64,
    pub write_timeout_secs: u64,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            worker_threads: num_cpus::get(),
            max_connections: 10_000,
            request_body_limit: 16 * 1024 * 1024, // 16 MB
            keep_alive_secs: 75,
            read_timeout_secs: 30,
            write_timeout_secs: 30,
        }
    }
}

/// The TARVIX runtime handle. Manages the Tokio runtime and lifecycle.
pub struct Runtime {
    config: RuntimeConfig,
    handle: tokio::runtime::Handle,
}

impl Runtime {
    /// Create a new runtime with the given configuration.
    pub fn new(config: RuntimeConfig) -> TarvixResult<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(config.worker_threads)
            .thread_name("tarvix-runtime")
            .enable_all()
            .build()?;

        let handle = rt.handle().clone();

        info!(
            "Tarvix runtime initialized with {} worker threads",
            config.worker_threads
        );

        Ok(Self { config, handle })
    }

    /// Spawn a task on the runtime.
    pub fn spawn<F>(&self, future: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.handle.spawn(future)
    }

    /// Block on a future (useful for synchronous entry points).
    pub fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.handle.block_on(future)
    }

    /// Return the runtime configuration.
    pub fn config(&self) -> &RuntimeConfig {
        &self.config
    }
}

/// Bounded channel for sending messages between Python and Rust without
/// crossing the GIL unnecessarily.
pub struct BoundedChannel<T> {
    tx: mpsc::Sender<T>,
    rx: mpsc::Receiver<T>,
}

impl<T> BoundedChannel<T> {
    pub fn new(capacity: usize) -> Self {
        let (tx, rx) = mpsc::channel(capacity);
        Self { tx, rx }
    }

    pub fn sender(&self) -> mpsc::Sender<T> {
        self.tx.clone()
    }

    pub async fn recv(&mut self) -> Option<T> {
        self.rx.recv().await
    }
}

mod num_cpus {
    pub fn get() -> usize {
        std::thread::available_parallelism().map_or(1, |n| n.get())
    }
}
