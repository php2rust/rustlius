//! `sylius/sylius src/Sylius/Bundle/CoreBundle/ShippingMethod`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/ShippingMethod

pub mod updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    updater::declare();
}
