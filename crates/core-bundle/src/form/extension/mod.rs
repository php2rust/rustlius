//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension

pub mod address_type_extension;
pub mod cart_item_type_extension;
pub mod cart_type_extension;
pub mod catalog_promotion_type_extension;
pub mod channel_type_extension;
pub mod disabled_csrf_protection_form_extension;
pub mod order_type_extension;
pub mod payment_method_type_extension;
pub mod product_translation_type_extension;
pub mod product_type_extension;
pub mod product_variant_generation_type_extension;
pub mod product_variant_type_extension;
pub mod promotion_coupon_type_extension;
pub mod promotion_filter_collection_type_extension;
pub mod promotion_type_extension;
pub mod shipping_method_type_extension;
pub mod tax_rate_type_extension;
pub mod taxon_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_type_extension::declare();
    cart_item_type_extension::declare();
    cart_type_extension::declare();
    catalog_promotion_type_extension::declare();
    channel_type_extension::declare();
    disabled_csrf_protection_form_extension::declare();
    order_type_extension::declare();
    payment_method_type_extension::declare();
    product_translation_type_extension::declare();
    product_type_extension::declare();
    product_variant_generation_type_extension::declare();
    product_variant_type_extension::declare();
    promotion_coupon_type_extension::declare();
    promotion_filter_collection_type_extension::declare();
    promotion_type_extension::declare();
    shipping_method_type_extension::declare();
    tax_rate_type_extension::declare();
    taxon_type_extension::declare();
}
