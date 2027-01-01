//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Factory

pub mod add_to_cart_command_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_to_cart_command_factory::declare();
}
