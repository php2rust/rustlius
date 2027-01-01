//! `UniqueShopUserEmailValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/UniqueShopUserEmailValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\UniqueShopUserEmailValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private CanonicalizerInterface $canonicalizer")
        .property("private UserRepositoryInterface $shopUserRepository")
        .method(
            "__construct(\
                 CanonicalizerInterface $canonicalizer, UserRepositoryInterface \
                 $shopUserRepository)",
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
    this.set("canonicalizer", args[0].clone())?;
    this.set("shopUserRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if value.is_null() {
        return Ok(Value::Null);
    }
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\UniqueShopUserEmail"),
    ])?;
    let email_canonical = this.get("canonicalizer")?.call("canonicalize", &[value])?;
    let shop_user = this
        .get("shopUserRepository")?
        .call("findOneByEmail", &[&email_canonical])?;
    if shop_user.is_null() {
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("addViolation", &[&constraint.get("message")?])?;
    Ok(Value::Null)
}
