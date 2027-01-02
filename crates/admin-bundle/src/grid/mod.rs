//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Grid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid

pub mod admin_user_grid;
pub mod catalog_promotion_grid;
pub mod channel_grid;
pub mod channel_pricing_log_entry_grid;
pub mod country_grid;
pub mod currency_grid;
pub mod customer_grid;
pub mod customer_group_grid;
pub mod customer_order_grid;
pub mod exchange_rate_grid;
pub mod inventory_grid;
pub mod locale_grid;
pub mod order_grid;
pub mod payment_grid;
pub mod payment_method_grid;
pub mod payment_request_grid;
pub mod product_association_type_grid;
pub mod product_attribute_grid;
pub mod product_grid;
pub mod product_option_grid;
pub mod product_review_grid;
pub mod product_taxon_grid;
pub mod product_variant_grid;
pub mod product_variant_with_catalog_promotion_grid;
pub mod promotion_coupon_grid;
pub mod promotion_grid;
pub mod shipment_grid;
pub mod shipping_category_grid;
pub mod shipping_method_grid;
pub mod tax_category_grid;
pub mod tax_rate_grid;
pub mod taxon_grid;
pub mod zone_grid;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_user_grid::declare();
    catalog_promotion_grid::declare();
    channel_grid::declare();
    channel_pricing_log_entry_grid::declare();
    country_grid::declare();
    currency_grid::declare();
    customer_grid::declare();
    customer_group_grid::declare();
    customer_order_grid::declare();
    exchange_rate_grid::declare();
    inventory_grid::declare();
    locale_grid::declare();
    order_grid::declare();
    payment_grid::declare();
    payment_method_grid::declare();
    payment_request_grid::declare();
    product_association_type_grid::declare();
    product_attribute_grid::declare();
    product_grid::declare();
    product_option_grid::declare();
    product_review_grid::declare();
    product_taxon_grid::declare();
    product_variant_grid::declare();
    product_variant_with_catalog_promotion_grid::declare();
    promotion_coupon_grid::declare();
    promotion_grid::declare();
    shipment_grid::declare();
    shipping_category_grid::declare();
    shipping_method_grid::declare();
    tax_category_grid::declare();
    tax_rate_grid::declare();
    taxon_grid::declare();
    zone_grid::declare();
}
