//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Common`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Common

pub mod currency_switcher_component;
pub mod delivery_time_component;
pub mod locale_switcher_component;
pub mod taxon_menu_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency_switcher_component::declare();
    delivery_time_component::declare();
    locale_switcher_component::declare();
    taxon_menu_component::declare();
}
