//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main

pub mod administration_menu_provider;
pub mod catalog_menu_provider;
pub mod configuration_menu_provider;
pub mod customers_menu_provider;
pub mod dashboard_menu_provider;
pub mod event_menu_provider;
pub mod marketing_menu_provider;
pub mod official_support_menu_provider;
pub mod sales_menu_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    administration_menu_provider::declare();
    catalog_menu_provider::declare();
    configuration_menu_provider::declare();
    customers_menu_provider::declare();
    dashboard_menu_provider::declare();
    event_menu_provider::declare();
    marketing_menu_provider::declare();
    official_support_menu_provider::declare();
    sales_menu_provider::declare();
}
