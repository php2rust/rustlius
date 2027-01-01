//! `sylius/sylius src/Sylius/Component/Promotion/Event`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Event

pub mod catalog_promotion_created;
pub mod catalog_promotion_ended;
pub mod catalog_promotion_updated;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_created::declare();
    catalog_promotion_ended::declare();
    catalog_promotion_updated::declare();
}
