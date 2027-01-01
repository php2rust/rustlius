//! `PromotionCouponGeneratorInstructionFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Factory/PromotionCouponGeneratorInstructionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Factory\PromotionCouponGeneratorInstructionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Promotion\Factory\PromotionCouponGeneratorInstructionFactoryInterface"])
.import(&[r"Sylius\Component\Promotion\Generator\ReadablePromotionCouponGeneratorInstructionInterface"])
.method("createFromArray(array $data): ReadablePromotionCouponGeneratorInstructionInterface", create_from_array)
.register();
}

/// `createFromArray()`.
fn create_from_array(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    construct(
        r"Sylius\Component\Promotion\Generator\PromotionCouponGeneratorInstruction",
        &php::values(data)?.iter().collect::<Vec<_>>(),
    )
}
