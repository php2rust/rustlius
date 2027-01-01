//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
