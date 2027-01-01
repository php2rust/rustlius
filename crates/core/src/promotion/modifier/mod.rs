//! `sylius/sylius src/Sylius/Component/Core/Promotion/Modifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Modifier

pub mod order_promotions_usage_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_promotions_usage_modifier::declare();
}
