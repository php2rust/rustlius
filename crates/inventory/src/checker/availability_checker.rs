//! `AvailabilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Inventory/Checker/AvailabilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Inventory\Checker\AvailabilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface"])
        .import(&[r"Sylius\Component\Inventory\Model\StockableInterface"])
        .method(
            "isStockAvailable(StockableInterface $stockable): bool",
            is_stock_available,
        )
        .method(
            "isStockSufficient(StockableInterface $stockable, int $quantity): bool",
            is_stock_sufficient,
        )
        .register();
}

/// `isStockAvailable()`.
fn is_stock_available(this: &Value, args: &[Value]) -> Outcome {
    let stockable = &args[0];
    this.call("isStockSufficient", &[stockable, &Value::from(1)])
}

/// `isStockSufficient()`.
fn is_stock_sufficient(_: &Value, args: &[Value]) -> Outcome {
    let stockable = &args[0];
    let quantity = &args[1];
    Ok(Value::from(
        !stockable.call("isTracked", &[])?.is_truthy()
            || !ops::less(
                &ops::sub(
                    &stockable.call("getOnHand", &[])?,
                    &stockable.call("getOnHold", &[])?,
                )?,
                quantity,
            ),
    ))
}
