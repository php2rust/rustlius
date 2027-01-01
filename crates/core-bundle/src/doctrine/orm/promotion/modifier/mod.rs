//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Promotion/Modifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Promotion/Modifier

pub mod atomic_order_promotions_usage_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    atomic_order_promotions_usage_modifier::declare();
}
