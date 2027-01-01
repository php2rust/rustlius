//! `SafeGatewayConfigValuesValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/Constraints/SafeGatewayConfigValuesValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\Validator\Constraints\SafeGatewayConfigValuesValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method("private isInjectable(string $value): bool", is_injectable)
        .register();
}

/// `validate()`.
#[expect(
    clippy::suspicious_operation_groupings,
    reason = "the same condition as in PHP"
)]
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint
        .is_a(r"Sylius\Bundle\PaymentBundle\Validator\Constraints\SafeGatewayConfigValues")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\PaymentBundle\Validator\Constraints\SafeGatewayConfigValues",
                ),
            ],
        )?);
    }
    if !php::is_array(&[value])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, config_value) in value.pairs()? {
        if (php::is_string(&[&config_value])?.is_truthy()
            && this.call("isInjectable", &[&config_value])?.is_truthy())
            || (php::is_array(&[&config_value])?.is_truthy()
                && php::is_callable(&[&config_value])?.is_truthy())
        {
            this.get("context")?
                .call(
                    "buildViolation",
                    &[&constraint.get("forbiddenValueMessage")?],
                )?
                .call("addViolation", &[])?;
        }
    }
    Ok(Value::Null)
}

/// `isInjectable()`.
fn is_injectable(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if same(&Value::from(""), value) {
        return Ok(Value::from(false));
    }
    if same(
        &Value::from(1),
        &php::preg_match(&[&Value::from("/^%.*%$/"), value])?,
    ) {
        return Ok(Value::from(true));
    }
    if php::str_starts_with(&[value, &Value::from("@")])?.is_truthy() {
        return Ok(Value::from(true));
    }
    php::is_callable(&[value])
}
