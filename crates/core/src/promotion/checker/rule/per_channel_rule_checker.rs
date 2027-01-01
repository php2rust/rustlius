//! `PerChannelRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/PerChannelRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\PerChannelRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private RuleCheckerInterface $ruleChecker")
        .method(
            "__construct(RuleCheckerInterface $ruleChecker)",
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
    this.set("ruleChecker", args[0].clone())?;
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
    let channel = subject.call("getChannel", &[])?;
    if channel.is_null() {
        return Ok(Value::from(false));
    }
    let channel_code = channel.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)?
        || !php::is_array(&[&configuration.item(&channel_code)?])?.is_truthy()
    {
        return Ok(Value::from(false));
    }
    this.get("ruleChecker")?.call(
        "isEligible",
        &[subject, &configuration.item(&channel_code)?],
    )
}
