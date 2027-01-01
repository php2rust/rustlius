//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Checker

pub mod finalized_payment_request_checker;
pub mod gateway_config_encryption_checker;
pub mod payment_method_gateway_factory_checker;
pub mod payment_request_duplication_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    finalized_payment_request_checker::declare();
    gateway_config_encryption_checker::declare();
    payment_method_gateway_factory_checker::declare();
    payment_request_duplication_checker::declare();
}
