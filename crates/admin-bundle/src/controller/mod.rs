//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller

pub mod customer_statistics_controller;
pub mod dashboard_controller;
pub mod impersonate_user_controller;
pub mod redirect_handler;
pub mod remove_catalog_promotion_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_statistics_controller::declare();
    dashboard_controller::declare();
    impersonate_user_controller::declare();
    redirect_handler::declare();
    remove_catalog_promotion_action::declare();
}
