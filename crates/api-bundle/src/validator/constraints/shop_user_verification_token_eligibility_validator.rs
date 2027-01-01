//! `ShopUserVerificationTokenEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ShopUserVerificationTokenEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShopUserVerificationTokenEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private RepositoryInterface $shopUserRepository")
        .method(
            "__construct(RepositoryInterface $shopUserRepository)",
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
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Account\VerifyShopUser"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShopUserVerificationTokenEligibility",
        ),
    ])?;
    let user = this.get("shopUserRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["emailVerificationToken" => value.get("token")?],
        )],
    )?;
    if user.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("message")?,
                &Value::from(php_array!["%verificationToken%" => value.get("token")?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
