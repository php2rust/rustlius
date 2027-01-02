//! `payum/core Payum/Core/Bridge`.
//!
//! Upstream: payum/core Payum/Core/Bridge

pub mod symfony;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    symfony::declare();
}
