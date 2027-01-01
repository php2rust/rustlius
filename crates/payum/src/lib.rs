//! What the shop needs of Payum.
//!
//! Upstream: payum/core

pub mod model;
pub mod random;

use std::sync::Once;

/// Registers the classes of the package.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(model::declare);
}
