//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Extension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Extension

pub mod update_payment_state_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    update_payment_state_extension::declare();
}
