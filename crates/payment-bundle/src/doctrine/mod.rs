//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
