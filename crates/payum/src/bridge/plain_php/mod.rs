//! `payum/core Payum/Core/Bridge/PlainPhp`.
//!
//! Upstream: payum/core Payum/Core/Bridge/PlainPhp

pub mod action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
}
