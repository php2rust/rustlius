//! `sylius/sylius src/Sylius/Component/Promotion/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Action

pub mod promotion_applicator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_applicator::declare();
}
