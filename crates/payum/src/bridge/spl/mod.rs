//! `payum/core Payum/Core/Bridge/Spl`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Spl

pub mod array_object;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    array_object::declare();
}
