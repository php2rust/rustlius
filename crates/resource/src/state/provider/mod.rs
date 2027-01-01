//! `sylius/resource/State/Provider`.
//!
//! Upstream: sylius/resource/State/Provider

pub mod factory_provider;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod provider;
pub mod read_provider;
pub mod security_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory_provider::declare();
    provider::declare();
    read_provider::declare();
    security_provider::declare();
}
