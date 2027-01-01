//! `sylius/sylius src/Sylius/Component/Core/Statistics/Registry`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Registry

pub mod orders_count_provider_registry;
pub mod orders_totals_providers_registry;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orders_count_provider_registry::declare();
    orders_totals_providers_registry::declare();
}
