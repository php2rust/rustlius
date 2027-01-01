//! `OrderTotalRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Rule/OrderTotalRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Shipping\Checker\Rule\OrderTotalRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Sylius\Component\Shipping\Checker\Rule\RuleCheckerInterface"])
        .import(&[r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
        .method(
            "isEligible(ShippingSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .method(
            "protected compare(int $total, int $threshold): bool",
            |_, _| {
                Err(php::abstract_method(
                    r"Sylius\Component\Core\Shipping\Checker\Rule\OrderTotalRuleChecker",
                    "compare",
                ))
            },
        )
        .register();
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    if !subject.is_a(r"Sylius\Component\Core\Model\ShipmentInterface") {
        return Ok(Value::from(false));
    }
    let order = subject.call("getOrder", &[])?;
    if order.is_null() {
        return Ok(Value::from(false));
    }
    let channel = order.call("getChannel", &[])?;
    if channel.is_null() {
        return Ok(Value::from(false));
    }
    let amount = match configuration
        .item(&channel.call("getCode", &[])?)?
        .item(&Value::from("amount"))?
    {
        Value::Null => Value::Null,
        value => value,
    };
    if amount.is_null() {
        return Ok(Value::from(false));
    }
    this.call("compare", &[&order.call("getItemsTotal", &[])?, &amount])
}
