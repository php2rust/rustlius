//! `sylius/sylius src/Sylius/Bundle/AdminBundle/PendingAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/PendingAction

pub mod provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    provider::declare();
}
