//! `sylius/sylius src/Sylius/Bundle/OrderBundle/NumberAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/NumberAssigner

pub mod order_number_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_number_assigner::declare();
}
