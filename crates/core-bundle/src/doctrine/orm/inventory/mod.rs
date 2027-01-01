//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Inventory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Inventory

pub mod operator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    operator::declare();
}
