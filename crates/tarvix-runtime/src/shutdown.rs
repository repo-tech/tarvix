//! Graceful shutdown coordination.
//!
//! Coordinates shutdown across the HTTP server, task workers, database pools,
//! and Python interpreter.

use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::info;

/// A shutdown signal that can be awaited by components that need to shut down
/// gracefully.
#[derive(Debug)]
pub struct ShutdownSignal {
    rx: broadcast::Receiver<()>,
}

impl ShutdownSignal {
    /// Create a new shutdown signal and its sender.
    pub fn new() -> (ShutdownSender, ShutdownSignal) {
        let (tx, rx) = broadcast::channel(16);
        (ShutdownSender { tx }, ShutdownSignal { rx })
    }

    /// Wait until shutdown is triggered.
    pub async fn wait(&mut self) {
        let _ = self.rx.recv().await;
    }
}

/// The sender side of the shutdown signal.
#[derive(Debug, Clone)]
pub struct ShutdownSender {
    tx: broadcast::Sender<()>,
}

impl ShutdownSender {
    /// Trigger shutdown. All components awaiting `ShutdownSignal::wait` will
    /// be notified.
    pub fn shutdown(&self) {
        let _ = self.tx.send(());
        info!("Shutdown signal triggered");
    }
}

/// Coordinates graceful shutdown across multiple components.
pub struct ShutdownCoordinator {
    sender: ShutdownSender,
}

impl ShutdownCoordinator {
    pub fn new() -> (Self, ShutdownSignal) {
        let (sender, signal) = ShutdownSignal::new();
        (Self { sender }, signal)
    }

    pub fn sender(&self) -> ShutdownSender {
        self.sender.clone()
    }
}
