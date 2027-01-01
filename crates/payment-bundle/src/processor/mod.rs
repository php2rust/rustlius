//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Processor

pub mod http_response_processor;
pub mod notify_payload_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_response_processor::declare();
    notify_payload_processor::declare();
}
