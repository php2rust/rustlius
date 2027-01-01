//! `UniqueReviewerEmailValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/UniqueReviewerEmailValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\UniqueReviewerEmailValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private TokenStorageInterface $tokenStorage")
        .property("private AuthorizationCheckerInterface $authorizationChecker")
        .method(
            "__construct(\
                 UserRepositoryInterface $userRepository, TokenStorageInterface $tokenStorage, \
                 AuthorizationCheckerInterface $authorizationChecker)",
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
    this.set("userRepository", args[0].clone())?;
    this.set("tokenStorage", args[1].clone())?;
    this.set("authorizationChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\UniqueReviewerEmail"),
    ])?;
    let customer = value.call("getAuthor", &[])?;
    if !customer.is_null() {
        if customer.call("getEmail", &[])?.is_null() {
            return Ok(Value::Null);
        }
        if same(
            &customer.call("getEmail", &[])?,
            &this.call("getAuthenticatedUserEmail", &[])?,
        ) {
            return Ok(Value::Null);
        }
    }
    if !customer.is_null()
        && !this
            .get("userRepository")?
            .call("findOneByEmail", &[&customer.call("getEmail", &[])?])?
            .is_null()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("author")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}

/// `getAuthenticatedUserEmail()`.
fn get_authenticated_user_email(this: &Value, _: &[Value]) -> Outcome {
    let token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null() {
        return Ok(Value::Null);
    }
    if !this
        .get("authorizationChecker")?
        .call("isGranted", &[&Value::from("IS_AUTHENTICATED_REMEMBERED")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let user = token.call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Ok(Value::Null);
    }
    user.call("getEmail", &[])
}
