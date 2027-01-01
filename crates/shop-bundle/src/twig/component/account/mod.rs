//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Account

pub mod address;
pub mod change_password_form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address::declare();
    change_password_form_component::declare();
}
