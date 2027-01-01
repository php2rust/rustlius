//! `sylius/resource/Symfony/Response`.
//!
//! Upstream: sylius/resource/Symfony/Response

pub mod api_headers_initiator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    api_headers_initiator::declare();
}
