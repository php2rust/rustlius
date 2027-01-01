//! `ShopUserResetPasswordTokenNotExpiredValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ShopUserResetPasswordTokenNotExpiredValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShopUserResetPasswordTokenNotExpiredValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private string $passwordResetTokenTtl")
        .method(
            "__construct(UserRepositoryInterface $userRepository, string $passwordResetTokenTtl)",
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
    this.set("userRepository", args[0].clone())?;
    this.set("passwordResetTokenTtl", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::string(&[value])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShopUserResetPasswordTokenNotExpired",
        ),
    ])?;
    let user = this.get("userRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["passwordResetToken" => value.clone()],
        )],
    )?;
    if user.is_null() {
        return Ok(Value::Null);
    }
    let lifetime = construct("DateInterval", &[&this.get("passwordResetTokenTtl")?])?;
    if user
        .call("isPasswordRequestNonExpired", &[&lifetime])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("addViolation", &[&constraint.get("message")?])?;
    Ok(Value::Null)
}
