//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
