//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Doctrine/ORM

pub mod order_item_repository;
pub mod order_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_repository::declare();
    order_repository::declare();
}
