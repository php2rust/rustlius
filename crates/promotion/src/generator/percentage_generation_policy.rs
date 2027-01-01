//! `PercentageGenerationPolicy`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Generator/PercentageGenerationPolicy.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Generator\PercentageGenerationPolicy";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Generator\GenerationPolicyInterface"])
        .import(&[r"Sylius\Component\Promotion\Repository\PromotionCouponRepositoryInterface"])
        .property("private PromotionCouponRepositoryInterface $couponRepository")
        .property("private float $ratio")
        .method(
            "__construct(\
                 PromotionCouponRepositoryInterface $couponRepository, float $ratio = 0.5)",
            constructor,
        )
        .method(
            "isGenerationPossible(\
                 ReadablePromotionCouponGeneratorInstructionInterface $instruction): bool",
            is_generation_possible,
        )
        .method(
            "getPossibleGenerationAmount(\
                 ReadablePromotionCouponGeneratorInstructionInterface $instruction): int",
            get_possible_generation_amount,
        )
        .method(
            "private calculatePossibleGenerationAmount(\
                 ReadablePromotionCouponGeneratorInstructionInterface $instruction): int",
            calculate_possible_generation_amount,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("couponRepository", args[0].clone())?;
    this.set("ratio", args[1].clone())?;
    Ok(Value::Null)
}

/// `isGenerationPossible()`.
fn is_generation_possible(this: &Value, args: &[Value]) -> Outcome {
    let instruction = &args[0];
    let expected_generation_amount = instruction.call("getAmount", &[])?;
    let possible_generation_amount =
        this.call("calculatePossibleGenerationAmount", &[instruction])?;
    Ok(Value::from(!ops::less(
        &possible_generation_amount,
        &expected_generation_amount,
    )))
}

/// `getPossibleGenerationAmount()`.
fn get_possible_generation_amount(this: &Value, args: &[Value]) -> Outcome {
    let instruction = &args[0];
    this.call("calculatePossibleGenerationAmount", &[instruction])
}

/// `calculatePossibleGenerationAmount()`.
fn calculate_possible_generation_amount(this: &Value, args: &[Value]) -> Outcome {
    let instruction = &args[0];
    let expected_amount = instruction.call("getAmount", &[])?;
    let expected_code_length = instruction.call("getCodeLength", &[])?;
    assert::all_not_null(&[
        &Value::from(php_array![
            expected_amount.clone(),
            expected_code_length.clone()
        ]),
        &Value::from("Code length or amount cannot be null."),
    ])?;
    let generated_amount = this.get("couponRepository")?.call(
        "countByCodeLength",
        &[
            &expected_code_length,
            &instruction.call("getPrefix", &[])?,
            &instruction.call("getSuffix", &[])?,
        ],
    )?;
    let code_combination = ops::mul(
        &ops::pow(&Value::from(16), &expected_code_length)?,
        &this.get("ratio")?,
    )?;
    if !ops::less(&code_combination, &Value::from(9223372036854775807)) {
        return ops::sub(&Value::from(9223372036854775807), &generated_amount);
    }
    ops::sub(&php::intval(&code_combination), &generated_amount)
}
