//! TARVIX Tasks — background task engine with Tokio workers.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use tarvix_core::TarvixResult;

/// Task queue manager.
pub struct TaskQueue;

impl TaskQueue {
    pub fn new() -> Self {
        Self
    }

    pub async fn enqueue(&self) -> TarvixResult<()> {
        Err(tarvix_core::TarvixError::Task(
            "not implemented".to_string(),
        ))
    }
}
