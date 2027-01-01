//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component

pub mod account;
pub mod cart;
pub mod checkout;
pub mod common;
pub mod product;
pub mod product_review;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    cart::declare();
    checkout::declare();
    common::declare();
    product::declare();
    product_review::declare();
}
