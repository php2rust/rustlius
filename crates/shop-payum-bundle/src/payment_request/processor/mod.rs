//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Processor

pub mod after_token_request_processor;
pub mod request_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    after_token_request_processor::declare();
    request_processor::declare();
}
