//! `OrderItemAvailabilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory/Checker/OrderItemAvailabilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Inventory\Checker\OrderItemAvailabilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Inventory\Checker\OrderItemAvailabilityCheckerInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\OrderItemInterface"])
        .method(
            "isReservedStockSufficient(OrderItemInterface $orderItem): bool",
            is_reserved_stock_sufficient,
        )
        .register();
}

/// `isReservedStockSufficient()`.
fn is_reserved_stock_sufficient(_: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let variant = order_item.call("getVariant", &[])?;
    if !variant.call("isTracked", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    let quantity = order_item.call("getQuantity", &[])?;
    Ok(Value::from(
        !ops::less(
            &ops::sub(&variant.call("getOnHold", &[])?, &quantity)?,
            &Value::from(0),
        ) && !ops::less(
            &ops::sub(&variant.call("getOnHand", &[])?, &quantity)?,
            &Value::from(0),
        ),
    ))
}
