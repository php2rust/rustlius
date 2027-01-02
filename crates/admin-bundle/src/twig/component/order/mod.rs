//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Order

pub mod address_history_component;
pub mod form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_history_component::declare();
    form_component::declare();
}
