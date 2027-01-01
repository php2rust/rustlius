//! `sylius/sylius src/Sylius/Component/Core/Customer/Statistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer/Statistics

pub mod customer_statistics;
pub mod customer_statistics_provider;
pub mod per_channel_customer_statistics;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_statistics::declare();
    customer_statistics_provider::declare();
    per_channel_customer_statistics::declare();
}
