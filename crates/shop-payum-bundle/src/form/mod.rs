//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Form

pub mod extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    extension::declare();
}
