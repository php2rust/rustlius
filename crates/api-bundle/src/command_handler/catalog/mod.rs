//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Catalog`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Catalog

pub mod add_product_review_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_product_review_handler::declare();
}
