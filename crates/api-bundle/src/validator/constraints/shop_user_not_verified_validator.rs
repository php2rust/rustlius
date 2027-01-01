//! `ShopUserNotVerifiedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ShopUserNotVerifiedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShopUserNotVerifiedValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .method(
            "__construct(UserRepositoryInterface $shopUserRepository)",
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
    this.set("shopUserRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Account\RequestShopUserVerification"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShopUserNotVerified"),
    ])?;
    let shop_user = this
        .get("shopUserRepository")?
        .call("find", &[&value.get("shopUserId")?])?;
    assert::not_null(&[&shop_user])?;
    if !shop_user.call("isVerified", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.get("context")?.call(
        "addViolation",
        &[
            &constraint.get("message")?,
            &Value::from(php_array!["%email%" => shop_user.call("getEmail", &[])?]),
        ],
    )?;
    Ok(Value::Null)
}
