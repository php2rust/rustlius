//! `OrderTotalGreaterThanOrEqualRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Rule/OrderTotalGreaterThanOrEqualRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Shipping\Checker\Rule\OrderTotalGreaterThanOrEqualRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Core\Shipping\Checker\Rule\OrderTotalRuleChecker")
        .method(
            "protected compare(int $total, int $threshold): bool",
            compare,
        )
        .register();
}

/// `compare()`.
fn compare(_: &Value, args: &[Value]) -> Outcome {
    let total = &args[0];
    let threshold = &args[1];
    Ok(Value::from(!ops::less(total, threshold)))
}
