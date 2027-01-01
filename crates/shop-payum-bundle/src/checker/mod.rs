//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Checker

pub mod gateway_config_encryption_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_config_encryption_checker::declare();
}
