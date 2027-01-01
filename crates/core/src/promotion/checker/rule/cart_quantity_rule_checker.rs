//! `CartQuantityRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/CartQuantityRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\CartQuantityRuleChecker";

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
            &Value::from(r"Sylius\Component\Core\Promotion\Checker\Rule\CartQuantityRuleChecker"),
        ])?;
    }
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    if !subject.is_a(r"Sylius\Component\Promotion\Model\CountablePromotionSubjectInterface") {
        return Ok(Value::from(false));
    }
    let promotion_subject_count = subject.call("getPromotionSubjectCount", &[])?;
    let count = configuration.item(&Value::from("count"))?;
    let comparison_operator = match configuration.item(&Value::from("comparison_operator"))? {
        Value::Null => this
            .call("getComparisonOperatorMatcher", &[])?
            .call("getDefaultComparisonOperator", &[])?,
        value => value,
    };
    this.call("getComparisonOperatorMatcher", &[])?.call(
        "match",
        &[&promotion_subject_count, &count, &comparison_operator],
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
