//! `AdminResetPasswordTokenNonExpiredValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/AdminResetPasswordTokenNonExpiredValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\AdminResetPasswordTokenNonExpiredValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private UserRepositoryInterface $adminUserRepository")
        .property("private string $tokenTtl")
        .method(
            "__construct(UserRepositoryInterface $adminUserRepository, string $tokenTtl)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adminUserRepository", args[0].clone())?;
    this.set("tokenTtl", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\CoreBundle\Command\Admin\Account\ResetPassword"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\AdminResetPasswordTokenNonExpired",
        ),
    ])?;
    let user = this.get("adminUserRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["passwordResetToken" => value.get("token")?],
        )],
    )?;
    if user.is_null() {
        return Ok(Value::Null);
    }
    let lifetime = construct("DateInterval", &[&this.get("tokenTtl")?])?;
    if !user
        .call("isPasswordRequestNonExpired", &[&lifetime])?
        .is_truthy()
    {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
