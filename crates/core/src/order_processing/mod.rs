//! `sylius/sylius src/Sylius/Component/Core/OrderProcessing`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing

pub mod order_adjustments_clearer;
pub mod order_item_unit_adjustments_preloader;
pub mod order_payment_processor;
pub mod order_prices_recalculator;
pub mod order_promotion_processor;
pub mod order_shipment_processor;
pub mod order_taxes_processor;
pub mod shipping_charges_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_adjustments_clearer::declare();
    order_item_unit_adjustments_preloader::declare();
    order_payment_processor::declare();
    order_prices_recalculator::declare();
    order_promotion_processor::declare();
    order_shipment_processor::declare();
    order_taxes_processor::declare();
    shipping_charges_processor::declare();
}
