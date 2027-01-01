//! `OrderPaymentRequestEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Checker/OrderPaymentRequestEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Checker\OrderPaymentRequestEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ApiBundle\Checker\OrderPaymentRequestEligibilityCheckerInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\OrderInterface"])
        .method("isEligible(OrderInterface $order): bool", is_eligible)
        .register();
}

/// `isEligible()`.
fn is_eligible(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    Ok(Value::from(same(
        &order.call("getCheckoutState", &[])?,
        &Value::from("completed"),
    )))
}
