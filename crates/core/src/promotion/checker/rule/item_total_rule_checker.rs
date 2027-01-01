//! `ItemTotalRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/ItemTotalRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\ItemTotalRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private ?ComparisonOperatorMatcherInterface $comparisonOperatorMatcher")
        .method(
            "__construct(?ComparisonOperatorMatcherInterface $comparisonOperatorMatcher = null)",
            constructor,
        )
        .method(
            "isEligible(PromotionSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .method(
            "private getComparisonOperatorMatcher(): ComparisonOperatorMatcherInterface",
            get_comparison_operator_matcher,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("comparisonOperatorMatcher", args[0].clone())?;
    if this.get("comparisonOperatorMatcher")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/core"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(
                r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
            ),
            &Value::from(r"Sylius\Component\Core\Promotion\Checker\Rule\ItemTotalRuleChecker"),
        ])?;
    }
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
    let channel_code = subject.call("getChannel", &[])?.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)? {
        return Ok(Value::from(false));
    }
    let channel_config = configuration.item(&channel_code)?;
    let promotion_subject_total = subject.call("getPromotionSubjectTotal", &[])?;
    let amount = channel_config.item(&Value::from("amount"))?;
    let comparison_operator = match channel_config.item(&Value::from("comparison_operator"))? {
        Value::Null => this
            .call("getComparisonOperatorMatcher", &[])?
            .call("getDefaultComparisonOperator", &[])?,
        value => value,
    };
    this.call("getComparisonOperatorMatcher", &[])?.call(
        "match",
        &[&promotion_subject_total, &amount, &comparison_operator],
    )
}

/// `getComparisonOperatorMatcher()`.
fn get_comparison_operator_matcher(this: &Value, _: &[Value]) -> Outcome {
    Ok({
        if this.get("comparisonOperatorMatcher")?.is_null() {
            this.set(
                "comparisonOperatorMatcher",
                construct(
                    r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcher",
                    &[],
                )?,
            )?;
        }
        this.get("comparisonOperatorMatcher")?
    })
}
