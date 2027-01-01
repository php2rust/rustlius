//! `sylius/sylius src/Sylius/Component/Core/Payment/Remover`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/Remover

pub mod order_payments_remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_payments_remover::declare();
}
