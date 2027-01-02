//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Controller

pub mod add_to_cart_command;
pub mod order_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_to_cart_command::declare();
    order_controller::declare();
}
