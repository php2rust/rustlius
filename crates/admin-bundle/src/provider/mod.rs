//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Provider

pub mod logged_in_admin_user_provider;
pub mod payment_gateway_methods_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    logged_in_admin_user_provider::declare();
    payment_gateway_methods_provider::declare();
}
