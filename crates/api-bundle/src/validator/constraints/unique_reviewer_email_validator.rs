//! `UniqueReviewerEmailValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/UniqueReviewerEmailValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\UniqueReviewerEmailValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Bundle\ApiBundle\Context\UserContextInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .property("private UserContextInterface $userContext")
        .method(
            "__construct(\
                 UserRepositoryInterface $shopUserRepository, UserContextInterface \
                 $userContext)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private getAuthenticatedUserEmail(): ?string",
            get_authenticated_user_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("userContext", args[1].clone())?;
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
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\UniqueReviewerEmail"),
    ])?;
    if same(value, &this.call("getAuthenticatedUserEmail", &[])?) {
        return Ok(Value::Null);
    }
    if !this
        .get("shopUserRepository")?
        .call("findOneByEmail", &[value])?
        .is_null()
    {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}

/// `getAuthenticatedUserEmail()`.
fn get_authenticated_user_email(this: &Value, _: &[Value]) -> Outcome {
    let user = this.get("userContext")?.call("getUser", &[])?;
    if user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        return user.call("getEmail", &[]);
    }
    Ok(Value::Null)
}
