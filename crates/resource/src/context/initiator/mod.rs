//! `sylius/resource/Context/Initiator`.
//!
//! Upstream: sylius/resource/Context/Initiator

pub mod request_context_initiator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_context_initiator::declare();
}
