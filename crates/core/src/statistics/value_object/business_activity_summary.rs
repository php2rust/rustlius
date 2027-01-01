//! `BusinessActivitySummary`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/ValueObject/BusinessActivitySummary.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Statistics\ValueObject\BusinessActivitySummary";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private int $totalSales")
        .property("private int $paidOrdersCount")
        .property("private int $newCustomersCount")
        .method(
            "__construct(int $totalSales, int $paidOrdersCount, int $newCustomersCount)",
            constructor,
        )
        .getter("getTotalSales(): int", "totalSales")
        .getter("getPaidOrdersCount(): int", "paidOrdersCount")
        .getter("getNewCustomersCount(): int", "newCustomersCount")
        .method("getAverageOrderValue(): int", get_average_order_value)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("totalSales", args[0].clone())?;
    this.set("paidOrdersCount", args[1].clone())?;
    this.set("newCustomersCount", args[2].clone())?;
    Ok(Value::Null)
}

/// `getAverageOrderValue()`.
fn get_average_order_value(this: &Value, _: &[Value]) -> Outcome {
    if same(&Value::from(0), &this.get("paidOrdersCount")?) {
        return Ok(Value::from(0));
    }
    Ok(php::intval(&php::round(&[&ops::div(
        &this.get("totalSales")?,
        &this.get("paidOrdersCount")?,
    )?])?))
}
