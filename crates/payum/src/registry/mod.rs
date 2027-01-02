//! `payum/core Payum/Core/Registry`.
//!
//! Upstream: payum/core Payum/Core/Registry

pub mod abstract_registry;
pub mod dynamic_registry;
pub mod fallback_registry;
pub mod simple_registry;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_registry::declare();
    dynamic_registry::declare();
    fallback_registry::declare();
    simple_registry::declare();
}
