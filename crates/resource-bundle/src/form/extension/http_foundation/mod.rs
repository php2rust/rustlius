//! `sylius/resource-bundle src/Bundle/Form/Extension/HttpFoundation`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form/Extension/HttpFoundation

pub mod http_foundation_request_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_foundation_request_handler::declare();
}
