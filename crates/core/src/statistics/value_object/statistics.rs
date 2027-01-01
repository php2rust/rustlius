//! `Statistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/ValueObject/Statistics.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Statistics\ValueObject\Statistics";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private array $sales")
        .property("private BusinessActivitySummary $businessActivitySummary")
        .method(
            "__construct(array $sales, BusinessActivitySummary $businessActivitySummary)",
            constructor,
        )
        .getter("getSales(): array", "sales")
        .getter(
            "getBusinessActivitySummary(): BusinessActivitySummary",
            "businessActivitySummary",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("sales", args[0].clone())?;
    this.set("businessActivitySummary", args[1].clone())?;
    Ok(Value::Null)
}
