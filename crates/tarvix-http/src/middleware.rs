//! Native middleware execution chain.
//!
//! Middleware runs entirely in Rust, before and after Python handlers.

use tarvix_core::traits::{Handler, HandlerInput, HandlerOutput, Middleware};
use tarvix_core::TarvixResult;

/// A chain of middleware executed in order.
pub struct MiddlewareChain {
    middlewares: Vec<Box<dyn Middleware>>,
}

impl MiddlewareChain {
    pub fn new() -> Self {
        Self {
            middlewares: Vec::new(),
        }
    }

    pub fn add(&mut self, middleware: Box<dyn Middleware>) {
        self.middlewares.push(middleware);
    }

    /// Execute the `before_request` phase of all middleware in order.
    pub async fn before_request(
        &self,
        ctx: &mut tarvix_core::traits::MiddlewareContext,
    ) -> TarvixResult<()> {
        for mw in &self.middlewares {
            mw.before_request(ctx).await?;
        }
        Ok(())
    }

    /// Execute the `after_request` phase of all middleware in reverse order.
    pub async fn after_request(
        &self,
        ctx: &mut tarvix_core::traits::MiddlewareContext,
        response: tarvix_core::traits::Response,
    ) -> TarvixResult<tarvix_core::traits::Response> {
        let mut resp = response;
        for mw in self.middlewares.iter().rev() {
            resp = mw.after_request(ctx, resp).await?;
        }
        Ok(resp)
    }
}
