//! `sylius/sylius src/Sylius/Component/Payment/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Exception

pub mod invalid_payment_request_payload_exception;
pub mod payment_request_not_found_exception;
pub mod unresolved_default_payment_method_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    invalid_payment_request_payload_exception::declare();
    payment_request_not_found_exception::declare();
    unresolved_default_payment_method_exception::declare();
}
