//! `sylius/sylius src/Sylius/Component/Core/Promotion/Remover`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Remover

pub mod unused_promotion_coupon_remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    unused_promotion_coupon_remover::declare();
}
