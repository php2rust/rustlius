//! `sylius/sylius src/Sylius/Component/Core/Statistics/Provider/OrdersCount`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider/OrdersCount

pub mod day_based_orders_count_provider;
pub mod month_based_orders_count_provider;
pub mod year_based_orders_count_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    day_based_orders_count_provider::declare();
    month_based_orders_count_provider::declare();
    year_based_orders_count_provider::declare();
}
