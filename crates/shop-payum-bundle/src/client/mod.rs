//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Client`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Client

pub mod paypal_header_injecting_client;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    paypal_header_injecting_client::declare();
}
