//! `sylius/sylius src/Sylius/Bundle/UserBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
