//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Criteria`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Criteria

pub mod date_range;
pub mod enabled;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    date_range::declare();
    enabled::declare();
}
