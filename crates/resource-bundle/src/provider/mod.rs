//! `sylius/resource-bundle src/Bundle/Provider`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Provider

pub mod request_parameter_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_parameter_provider::declare();
}
