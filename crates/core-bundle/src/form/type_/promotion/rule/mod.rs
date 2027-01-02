//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Rule

pub mod channel_based_cart_quantity_configuration_type;
pub mod channel_based_contains_product_configuration_type;
pub mod channel_based_customer_group_configuration_type;
pub mod channel_based_has_taxon_configuration_type;
pub mod channel_based_item_total_configuration_type;
pub mod channel_based_nth_order_configuration_type;
pub mod channel_based_shipping_country_configuration_type;
pub mod channel_based_total_of_items_from_taxon_configuration_type;
pub mod contains_product_configuration_type;
pub mod customer_group_configuration_type;
pub mod has_taxon_configuration_type;
pub mod nth_order_configuration_type;
pub mod shipping_country_configuration_type;
pub mod total_of_items_from_taxon_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_cart_quantity_configuration_type::declare();
    channel_based_contains_product_configuration_type::declare();
    channel_based_customer_group_configuration_type::declare();
    channel_based_has_taxon_configuration_type::declare();
    channel_based_item_total_configuration_type::declare();
    channel_based_nth_order_configuration_type::declare();
    channel_based_shipping_country_configuration_type::declare();
    channel_based_total_of_items_from_taxon_configuration_type::declare();
    contains_product_configuration_type::declare();
    customer_group_configuration_type::declare();
    has_taxon_configuration_type::declare();
    nth_order_configuration_type::declare();
    shipping_country_configuration_type::declare();
    total_of_items_from_taxon_configuration_type::declare();
}
