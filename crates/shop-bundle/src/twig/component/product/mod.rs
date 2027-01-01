//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product

pub mod add_to_cart_form_component;
pub mod association_component;
pub mod breadcrumb_component;
pub mod by_slug_component;
pub mod card_component;
pub mod list_component;
pub mod price_component;
pub mod summary_component;
pub mod trait_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_to_cart_form_component::declare();
    association_component::declare();
    breadcrumb_component::declare();
    by_slug_component::declare();
    card_component::declare();
    list_component::declare();
    price_component::declare();
    summary_component::declare();
    trait_::declare();
}
