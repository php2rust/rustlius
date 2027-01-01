//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
