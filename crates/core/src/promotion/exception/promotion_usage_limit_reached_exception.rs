//! `PromotionUsageLimitReachedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Exception/PromotionUsageLimitReachedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Doctrine\ORM\OptimisticLockException")
        .method("private __construct(string $message)", constructor)
        .method(
            "static withPromotionCode(string $code): self",
            with_promotion_code,
        )
        .method(
            "static withCouponCode(string $code): self",
            with_coupon_code,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    this.call_of(
        r"Doctrine\ORM\OptimisticLockException",
        "__construct",
        &[message, &Value::Null],
    )?;
    Ok(Value::Null)
}

/// `withPromotionCode()`.
fn with_promotion_code(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    construct(
        r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException",
        &[&php::sprintf(&[
            &Value::from("The \"%s\" promotion is no longer applicable."),
            code,
        ])?],
    )
}

/// `withCouponCode()`.
fn with_coupon_code(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    construct(
        r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException",
        &[&php::sprintf(&[
            &Value::from("The \"%s\" promotion coupon is no longer applicable."),
            code,
        ])?],
    )
}
