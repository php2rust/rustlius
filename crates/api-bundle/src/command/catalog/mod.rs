//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Catalog`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Catalog

pub mod add_product_review;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_product_review::declare();
}
