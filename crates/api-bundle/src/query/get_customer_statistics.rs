//! `GetCustomerStatistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Query/GetCustomerStatistics.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Query\GetCustomerStatistics";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private int $customerId")
        .method("__construct(int $customerId)", constructor)
        .getter("getCustomerId(): int", "customerId")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerId", args[0].clone())?;
    Ok(Value::Null)
}
