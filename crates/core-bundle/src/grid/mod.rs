//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Grid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Grid

pub mod provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    provider::declare();
}
