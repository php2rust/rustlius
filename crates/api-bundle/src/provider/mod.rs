//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Provider

pub mod adjustment_order_provider;
pub mod composite_payment_configuration_provider;
pub mod liip_image_filters_provider;
pub mod path_prefix_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adjustment_order_provider::declare();
    composite_payment_configuration_provider::declare();
    liip_image_filters_provider::declare();
    path_prefix_provider::declare();
}
