//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Resetter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Resetter

pub mod cart_changes_resetter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_changes_resetter::declare();
}
