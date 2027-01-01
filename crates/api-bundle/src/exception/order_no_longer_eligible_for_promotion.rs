//! `OrderNoLongerEligibleForPromotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/OrderNoLongerEligibleForPromotion.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\OrderNoLongerEligibleForPromotion";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException")
        .method("__construct(string $promotionName)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let promotion_name = &args[0];
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from(
                "Order is no longer eligible for this %s promotion. Your cart was \
                 recalculated.",
            ),
            promotion_name,
        ])?],
    )?;
    Ok(Value::Null)
}
