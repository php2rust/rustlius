//! `sylius/sylius src/Sylius/Component/Core/Statistics/Provider/OrdersTotals`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/OrdersTotals

pub mod day_based_orders_total_provider;
pub mod month_based_orders_total_provider;
pub mod year_based_orders_total_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    day_based_orders_total_provider::declare();
    month_based_orders_total_provider::declare();
    year_based_orders_total_provider::declare();
}
