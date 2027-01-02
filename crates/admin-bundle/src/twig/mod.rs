//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig

pub mod attribute_extension;
pub mod channel_name_extension;
pub mod channels_currencies_extension;
pub mod component;
pub mod error_template_finder;
pub mod order_unit_taxes_extension;
pub mod payment_gateway_methods_extension;
pub mod payment_method_extension;
pub mod payment_method_gateway_factory_extension;
pub mod promotion_labels_extension;
pub mod shop_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute_extension::declare();
    channel_name_extension::declare();
    channels_currencies_extension::declare();
    component::declare();
    error_template_finder::declare();
    order_unit_taxes_extension::declare();
    payment_gateway_methods_extension::declare();
    payment_method_extension::declare();
    payment_method_gateway_factory_extension::declare();
    promotion_labels_extension::declare();
    shop_extension::declare();
}
