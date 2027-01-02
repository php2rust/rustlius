//! `sylius/grid-bundle src/Bundle/Doctrine`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Doctrine

pub mod dbal;
pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    dbal::declare();
    orm::declare();
}
