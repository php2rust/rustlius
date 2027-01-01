//! `sylius/sylius src/Sylius/Component/Core/Taxation/Applicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation/Applicator

pub mod order_item_units_taxes_applicator;
pub mod order_items_taxes_applicator;
pub mod order_shipment_taxes_applicator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_units_taxes_applicator::declare();
    order_items_taxes_applicator::declare();
    order_shipment_taxes_applicator::declare();
}
