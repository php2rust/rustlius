//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Doctrine/ORM

pub mod shipping_method_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shipping_method_repository::declare();
}
