//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Storage`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Storage

pub mod doctrine_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    doctrine_storage::declare();
}
