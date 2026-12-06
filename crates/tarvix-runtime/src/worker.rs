//! Worker pool management for background tasks.
//!
//! Manages Tokio-based worker pools with concurrency limits and bounded MPSC
//! channels for task distribution. Each worker owns its own channel; a
//! round-robin dispatcher submits tasks to workers.

use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::mpsc;
use tracing::info;

use tarvix_core::TarvixResult;

/// Configuration for a worker pool.
#[derive(Debug, Clone)]
pub struct WorkerPoolConfig {
    pub num_workers: usize,
    pub channel_capacity: usize,
}

impl Default for WorkerPoolConfig {
    fn default() -> Self {
        Self {
            num_workers: num_cpus::get(),
            channel_capacity: 1_000,
        }
    }
}

/// A task that can be executed by a worker.
pub type Task = Box<dyn FnOnce() + Send + 'static>;

/// A worker pool that executes tasks concurrently with bounded capacity.
pub struct WorkerPool {
    config: WorkerPoolConfig,
    workers: Vec<tokio::task::JoinHandle<()>>,
    senders: Vec<mpsc::Sender<Task>>,
    next: AtomicUsize,
}

impl WorkerPool {
    /// Create a new worker pool and start the workers.
    pub fn new(config: WorkerPoolConfig) -> Self {
        let mut workers = Vec::with_capacity(config.num_workers);
        let mut senders = Vec::with_capacity(config.num_workers);

        for id in 0..config.num_workers {
            let (sender, mut receiver): (mpsc::Sender<Task>, mpsc::Receiver<Task>) =
                mpsc::channel(config.channel_capacity);
            let handle = tokio::spawn(async move {
                info!("Worker {} started", id);
                while let Some(task) = receiver.recv().await {
                    task();
                }
                info!("Worker {} stopped", id);
            });
            workers.push(handle);
            senders.push(sender);
        }

        Self {
            config,
            workers,
            senders,
            next: AtomicUsize::new(0),
        }
    }

    /// Submit a task to the pool using round-robin dispatch.
    /// Returns an error if the selected channel is full.
    pub fn submit(&self, task: Task) -> TarvixResult<()> {
        let n = self.senders.len();
        let start = self.next.fetch_add(1, Ordering::Relaxed) % n;
        self.senders[start]
            .try_send(task)
            .map_err(|_| tarvix_core::TarvixError::Task("worker channel full".to_string()))
    }

    /// Return the number of workers.
    pub fn worker_count(&self) -> usize {
        self.config.num_workers
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        // Dropping all senders causes workers to exit their recv loop.
        for sender in self.senders.drain(..) {
            drop(sender);
        }
    }
}

mod num_cpus {
    pub fn get() -> usize {
        std::thread::available_parallelism().map_or(1, |n| n.get())
    }
}
