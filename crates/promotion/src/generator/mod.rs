//! `sylius/sylius src/Sylius/Component/Promotion/Generator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Generator

pub mod percentage_generation_policy;
pub mod promotion_coupon_generator;
pub mod promotion_coupon_generator_instruction;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    percentage_generation_policy::declare();
    promotion_coupon_generator::declare();
    promotion_coupon_generator_instruction::declare();
}
