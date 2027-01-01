//! `sylius/grid-bundle src/Bundle/Form/Type`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Form/Type

pub mod filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filter::declare();
}
