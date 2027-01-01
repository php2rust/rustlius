//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Taxation`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Taxation

pub mod strategy;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    strategy::declare();
}
