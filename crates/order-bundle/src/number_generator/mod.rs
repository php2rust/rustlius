//! `sylius/sylius src/Sylius/Bundle/OrderBundle/NumberGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/NumberGenerator

pub mod sequential_order_number_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    sequential_order_number_generator::declare();
}
