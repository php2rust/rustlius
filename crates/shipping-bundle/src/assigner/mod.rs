//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Assigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Assigner

pub mod shipping_date_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shipping_date_assigner::declare();
}
