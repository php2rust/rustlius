//! `CustomerGroupRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/CustomerGroupRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\CustomerGroupRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[r"Sylius\Component\Promotion\Model\PromotionSubjectInterface"])
        .method(
            "isEligible(PromotionSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .register();
}

/// `isEligible()`.
fn is_eligible(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\UnsupportedTypeException",
            &[
                subject,
                &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
            ],
        )?);
    }
    let customer = subject.call("getCustomer", &[])?;
    if customer.is_null() {
        return Ok(Value::from(false));
    }
    if !customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        return Ok(Value::from(false));
    }
    if customer.call("getGroup", &[])?.is_null() {
        return Ok(Value::from(false));
    }
    Ok(Value::from(same(
        &configuration.item(&Value::from("group_code"))?,
        &customer.call("getGroup", &[])?.call("getCode", &[])?,
    )))
}
