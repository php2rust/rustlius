//! `sylius/sylius src/Sylius/Component/Promotion/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Provider

pub mod active_promotions_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    active_promotions_provider::declare();
}
