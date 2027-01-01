//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Checkout/Address`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Checkout/Address

pub mod address_book_component;
pub mod form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_book_component::declare();
    form_component::declare();
}
