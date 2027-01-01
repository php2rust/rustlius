//! `sylius/sylius src/Sylius/Component/Core/Payment/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/Exception

pub mod not_provided_order_payment_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    not_provided_order_payment_exception::declare();
}
