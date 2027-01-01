//! `sylius/resource-bundle src/Bundle/Context/Initiator`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Context/Initiator

pub mod legacy_request_context_initiator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    legacy_request_context_initiator::declare();
}
