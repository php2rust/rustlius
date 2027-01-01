//! `sylius/sylius src/Sylius/Component/Order/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Factory

pub mod adjustment_factory;
pub mod order_item_unit_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adjustment_factory::declare();
    order_item_unit_factory::declare();
}
