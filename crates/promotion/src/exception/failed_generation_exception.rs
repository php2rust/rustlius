//! `FailedGenerationException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Exception/FailedGenerationException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Exception\FailedGenerationException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("InvalidArgumentException")
.import(&["Exception", r"Sylius\Component\Promotion\Generator\ReadablePromotionCouponGeneratorInstructionInterface"])
.method("__construct(\
                 ReadablePromotionCouponGeneratorInstructionInterface $instruction, int \
                 $exceptionCode = 0, ?Exception $previousException = null)", constructor)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let instruction = &args[0];
    let exception_code = &args[1];
    let previous_exception = &args[2];
    let message = php::sprintf(&[
        &Value::from(
            "Invalid coupon code length or coupons amount. It is not possible to generate \
                 %d unique coupons with %d code length",
        ),
        &instruction.call("getAmount", &[])?,
        &instruction.call("getCodeLength", &[])?,
    ])?;
    this.call_of(
        "InvalidArgumentException",
        "__construct",
        &[&message, exception_code, previous_exception],
    )?;
    Ok(Value::Null)
}
