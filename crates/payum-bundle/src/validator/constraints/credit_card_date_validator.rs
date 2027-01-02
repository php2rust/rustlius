//! `CreditCardDateValidator`.
//!
//! Upstream: payum/payum-bundle/Validator/Constraints/CreditCardDateValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Validator\Constraints\CreditCardDateValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .method("validate($value, Constraint $constraint): void", validate)
        .register();
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if value.is_null() {
        return Ok(Value::Null);
    }
    if !value.is_a("DateTime") {
        if php::method_exists(&[&this.get("context")?, &Value::from("buildViolation")])?.is_truthy()
        {
            this.get("context")?
                .call(
                    "buildViolation",
                    &[
                        &constraint.get("invalidMessage")?,
                        &Value::from(php_array!["{{ value }}" => value.clone()]),
                    ],
                )?
                .call("addViolation", &[])?;
            return Ok(Value::Null);
        }
        this.get("context")?.call(
            "addViolationAt",
            &[
                &Value::from("expireAt"),
                &constraint.get("invalidMessage")?,
                &Value::from(php_array!["{{ value }}" => value.clone()]),
            ],
        )?;
    }
    value.call("modify", &[&Value::from("last day of this month")])?;
    if !constraint.get("min")?.is_null() && ops::less(value, &constraint.get("min")?) {
        if php::method_exists(&[&this.get("context")?, &Value::from("buildViolation")])?.is_truthy()
        {
            this.get("context")?
                .call("buildViolation", &[&constraint.get("minMessage")?])?
                .call("atPath", &[&Value::from("expireAt")])?
                .call("addViolation", &[])?;
            return Ok(Value::Null);
        }
        this.get("context")?.call(
            "addViolationAt",
            &[&Value::from("expireAt"), &constraint.get("minMessage")?],
        )?;
    }
    Ok(Value::Null)
}
