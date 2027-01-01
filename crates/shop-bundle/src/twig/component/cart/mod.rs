//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Cart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Cart

pub mod form_component;
pub mod summary_component;
pub mod widget_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form_component::declare();
    summary_component::declare();
    widget_component::declare();
}
