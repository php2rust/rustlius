//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin

pub mod account;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
}
