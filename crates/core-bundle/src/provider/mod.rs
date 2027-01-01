//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Provider

pub mod channel_based_default_tax_zone_provider;
pub mod channel_based_product_translation_provider;
pub mod customer_provider;
pub mod fastest_delivery_time_provider;
pub mod flash_bag_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_default_tax_zone_provider::declare();
    channel_based_product_translation_provider::declare();
    customer_provider::declare();
    fastest_delivery_time_provider::declare();
    flash_bag_provider::declare();
}
