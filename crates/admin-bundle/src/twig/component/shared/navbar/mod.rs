//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared/Navbar`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared/Navbar

pub mod notifications_component;
pub mod shop_preview_component;
pub mod user_dropdown_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    notifications_component::declare();
    shop_preview_component::declare();
    user_dropdown_component::declare();
}
