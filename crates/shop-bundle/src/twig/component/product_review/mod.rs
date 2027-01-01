//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/ProductReview`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/ProductReview

pub mod count_component;
pub mod list_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    count_component::declare();
    list_component::declare();
}
