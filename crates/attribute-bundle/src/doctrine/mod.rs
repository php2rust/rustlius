//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
