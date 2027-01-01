//! `sylius/sylius src/Sylius/Bundle/CoreBundle/ShippingMethod/Updater`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/ShippingMethod/Updater

pub mod shipping_method_updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shipping_method_updater::declare();
}
