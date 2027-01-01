//! `sylius/sylius src/Sylius/Component/Promotion/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Factory

pub mod promotion_coupon_factory;
pub mod promotion_coupon_generator_instruction_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_coupon_factory::declare();
    promotion_coupon_generator_instruction_factory::declare();
}
