//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Installer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer

pub mod setup;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    setup::declare();
}
