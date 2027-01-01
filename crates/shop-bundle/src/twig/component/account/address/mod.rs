//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Account/Address`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Account/Address

pub mod default_form_component;
pub mod form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    default_form_component::declare();
    form_component::declare();
}
