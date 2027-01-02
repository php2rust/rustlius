//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Menu`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu

pub mod composite_menu_builder;
pub mod main_menu_builder;
pub mod provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_menu_builder::declare();
    main_menu_builder::declare();
    provider::declare();
}
