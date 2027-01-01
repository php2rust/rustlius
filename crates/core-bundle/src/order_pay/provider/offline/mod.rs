//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/Offline`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/Offline

pub mod status_http_response_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    status_http_response_provider::declare();
}
