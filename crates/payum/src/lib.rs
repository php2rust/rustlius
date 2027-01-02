//! What the shop needs of Payum.
//!
//! Upstream: payum/core

pub mod bridge;
pub mod exception;
pub mod model;
pub mod random;
pub mod reply;

use std::sync::Once;

static DECLARED: Once = Once::new();

/// Registers the classes of the package.
pub fn declare() {
    reply::declare();
    exception::declare();
    bridge::declare();
    DECLARED.call_once(model::declare);
}
