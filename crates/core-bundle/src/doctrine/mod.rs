//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
