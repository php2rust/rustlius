//! `sylius/sylius src/Sylius/Component/Core/Statistics/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Provider

pub mod business_activity_summary_provider;
pub mod orders_count;
pub mod orders_totals;
pub mod sales_statistics_provider;
pub mod statistics_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    business_activity_summary_provider::declare();
    orders_count::declare();
    orders_totals::declare();
    sales_statistics_provider::declare();
    statistics_provider::declare();
}
