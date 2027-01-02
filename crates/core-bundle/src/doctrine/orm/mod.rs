//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM

pub mod address_repository;
pub mod attribute_repository;
pub mod avatar_image_repository;
pub mod channel_pricing_log_entry_repository;
pub mod customer_repository;
pub mod handler;
pub mod inventory;
pub mod order_item_repository;
pub mod order_item_unit_repository;
pub mod order_repository;
pub mod payment_method_repository;
pub mod payment_repository;
pub mod product_association_repository;
pub mod product_option_repository;
pub mod product_repository;
pub mod product_review_repository;
pub mod product_taxon_repository;
pub mod product_variant_repository;
pub mod promotion;
pub mod promotion_repository;
pub mod shipment_repository;
pub mod shipping_category_repository;
pub mod shipping_method_repository;
pub mod user_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_repository::declare();
    attribute_repository::declare();
    avatar_image_repository::declare();
    channel_pricing_log_entry_repository::declare();
    customer_repository::declare();
    handler::declare();
    inventory::declare();
    order_item_repository::declare();
    order_item_unit_repository::declare();
    order_repository::declare();
    payment_method_repository::declare();
    payment_repository::declare();
    product_association_repository::declare();
    product_option_repository::declare();
    product_repository::declare();
    product_review_repository::declare();
    product_taxon_repository::declare();
    product_variant_repository::declare();
    promotion::declare();
    promotion_repository::declare();
    shipment_repository::declare();
    shipping_category_repository::declare();
    shipping_method_repository::declare();
    user_repository::declare();
}
