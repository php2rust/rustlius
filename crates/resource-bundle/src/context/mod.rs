//! `sylius/resource-bundle src/Bundle/Context`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Context

pub mod initiator;
pub mod option;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    initiator::declare();
    option::declare();
}
