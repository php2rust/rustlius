//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Form/Type

pub mod cart_item_type;
pub mod cart_type;
pub mod order_item_type;
pub mod order_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_item_type::declare();
    cart_type::declare();
    order_item_type::declare();
    order_type::declare();
}
