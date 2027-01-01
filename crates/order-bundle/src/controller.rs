//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Controller`: what the form
//! of a product gives.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Controller

pub mod add_to_cart_command;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_to_cart_command::declare();
}
