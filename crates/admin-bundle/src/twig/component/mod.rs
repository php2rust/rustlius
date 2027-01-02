//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component

pub mod customer;
pub mod dashboard;
pub mod order;
pub mod product;
pub mod product_attribute;
pub mod product_option;
pub mod product_variant;
pub mod promotion;
pub mod promotion_coupon;
pub mod shared;
pub mod shipment;
pub mod taxon;
pub mod zone;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer::declare();
    dashboard::declare();
    order::declare();
    product::declare();
    product_attribute::declare();
    product_option::declare();
    product_variant::declare();
    promotion::declare();
    promotion_coupon::declare();
    shared::declare();
    shipment::declare();
    taxon::declare();
    zone::declare();
}
