//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
