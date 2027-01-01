//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Menu`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Menu

pub mod account_menu_builder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account_menu_builder::declare();
}
