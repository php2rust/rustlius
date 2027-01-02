//! `sylius/sylius src/Sylius/Bundle/PayumBundle/HttpClient`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/HttpClient

pub mod http_client;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_client::declare();
}
