//! `ConfirmResetPasswordValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ConfirmResetPasswordValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ConfirmResetPasswordValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Account\ResetPassword"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\ConfirmResetPassword"),
    ])?;
    if !same(
        &value.get("confirmNewPassword")?,
        &value.get("newPassword")?,
    ) {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("newPassword")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
