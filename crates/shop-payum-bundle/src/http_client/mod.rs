//! `sylius/sylius src/Sylius/Bundle/PayumBundle/HttpClient`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/HttpClient

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod http_client;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_client::declare();
}
