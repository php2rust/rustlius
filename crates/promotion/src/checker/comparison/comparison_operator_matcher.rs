//! `ComparisonOperatorMatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Comparison/ComparisonOperatorMatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
        ])
        .method(
            "getAvailableComparisonOperators(): array",
            get_available_comparison_operators,
        )
        .method(
            "getDefaultComparisonOperator(): string",
            get_default_comparison_operator,
        )
        .method(
            "match(int $subjectValue, int $configuredValue, string $comparisonOperator): bool",
            match_,
        )
        .register();
}

/// `getAvailableComparisonOperators()`.
fn get_available_comparison_operators(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["greater_than_equal" => ">=", "equal" => "===", "different" => "!==", "lower_than" => "<", "lower_than_equal" => "<=", "greater_than" => ">"],
    ))
}

/// `getDefaultComparisonOperator()`.
fn get_default_comparison_operator(_: &Value, _: &[Value]) -> Outcome {
    Ok(">=".into())
}

/// `match()`.
fn match_(_: &Value, args: &[Value]) -> Outcome {
    let subject_value = &args[0];
    let configured_value = &args[1];
    let comparison_operator = &args[2];
    Ok({
        let subject = comparison_operator.clone();
        if same(&subject, &Value::from(">=")) {
            Value::from(!ops::less(subject_value, configured_value))
        } else if same(&subject, &Value::from("===")) {
            Value::from(same(subject_value, configured_value))
        } else if same(&subject, &Value::from("!==")) {
            Value::from(!same(subject_value, configured_value))
        } else if same(&subject, &Value::from("<")) {
            Value::from(ops::less(subject_value, configured_value))
        } else if same(&subject, &Value::from("<=")) {
            Value::from(!ops::less(configured_value, subject_value))
        } else if same(&subject, &Value::from(">")) {
            Value::from(ops::less(configured_value, subject_value))
        } else {
            Value::from(false)
        }
    })
}
