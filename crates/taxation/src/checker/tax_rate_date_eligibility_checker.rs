//! `TaxRateDateEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Checker/TaxRateDateEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxation\Checker\TaxRateDateEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Taxation\Checker\TaxRateDateEligibilityCheckerInterface"])
        .import(&[
            r"Sylius\Component\Taxation\Model\TaxRateInterface",
            r"Symfony\Component\Clock\ClockInterface",
        ])
        .property("private ClockInterface $clock")
        .method("__construct(ClockInterface $clock)", constructor)
        .method("isEligible(TaxRateInterface $taxRate): bool", is_eligible)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("clock", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let tax_rate = &args[0];
    let date = this.get("clock")?.call("now", &[])?;
    let start_date = tax_rate.call("getStartDate", &[])?;
    let end_date = tax_rate.call("getEndDate", &[])?;
    Ok(Value::from(
        (start_date.is_null() || !ops::less(&date, &start_date))
            && (end_date.is_null() || !ops::less(&end_date, &date)),
    ))
}
