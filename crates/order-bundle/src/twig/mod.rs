//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Twig

pub mod aggregate_adjustments_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    aggregate_adjustments_extension::declare();
}
