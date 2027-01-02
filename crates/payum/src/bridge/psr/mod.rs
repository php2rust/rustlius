//! `payum/core Payum/Core/Bridge/Psr`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Psr

pub mod log;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    log::declare();
}
