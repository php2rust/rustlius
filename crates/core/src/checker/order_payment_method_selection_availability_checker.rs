//! `OrderPaymentMethodSelectionAvailabilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/OrderPaymentMethodSelectionAvailabilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionAvailabilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionAvailabilityCheckerInterface"])
.import(&[r"Sylius\Component\Core\Model\OrderInterface"])
.method("isPaymentMethodSelectionAvailable(OrderInterface $order): bool", is_payment_method_selection_available)
.register();
}

/// `isPaymentMethodSelectionAvailable()`.
fn is_payment_method_selection_available(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    Ok(Value::from(ops::less(
        &Value::from(0),
        &order.call("getTotal", &[])?,
    )))
}
