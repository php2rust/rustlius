//! `NthOrderRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/NthOrderRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\NthOrderRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method(
            "isEligible(PromotionSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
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
    if !configuration.has_item(&Value::from("nth"))?
        || !php::is_int(&[&configuration.item(&Value::from("nth"))?])?.is_truthy()
    {
        return Ok(Value::from(false));
    }
    let customer = subject.call("getCustomer", &[])?;
    if !customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        return Ok(Value::from(false));
    }
    if customer.call("getId", &[])?.is_null() {
        return Ok(Value::from(same(
            &Value::from(1),
            &configuration.item(&Value::from("nth"))?,
        )));
    }
    Ok(Value::from(same(
        &this
            .get("orderRepository")?
            .call("countByCustomer", &[&customer])?,
        &ops::sub(&configuration.item(&Value::from("nth"))?, &Value::from(1))?,
    )))
}
