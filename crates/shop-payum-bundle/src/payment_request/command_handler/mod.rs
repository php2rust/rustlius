//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandHandler

pub mod model_payment_request_handler;
pub mod token_payment_request_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    model_payment_request_handler::declare();
    token_payment_request_handler::declare();
}
