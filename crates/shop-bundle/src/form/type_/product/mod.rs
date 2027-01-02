//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/Product`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/Product

pub mod product_review_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_review_type::declare();
}
