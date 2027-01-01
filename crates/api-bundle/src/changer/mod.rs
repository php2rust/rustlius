//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Changer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Changer

pub mod payment_method_changer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_method_changer::declare();
}
