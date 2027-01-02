//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Product`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Product

pub mod channel_pricing_type;
pub mod product_image_type;
pub mod product_review_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_pricing_type::declare();
    product_image_type::declare();
    product_review_type::declare();
}
