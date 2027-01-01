//! `sylius/resource-bundle src/Bundle/Doctrine/ORM/Form`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Doctrine/ORM/Form

pub mod builder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    builder::declare();
}
