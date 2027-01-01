//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Adder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Adder

pub mod cart_item_adder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_item_adder::declare();
}
