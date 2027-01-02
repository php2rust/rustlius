//! `payum/core Payum/Core/Debug`.
//!
//! Upstream: payum/core Payum/Core/Debug

pub mod humanify;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    humanify::declare();
}
