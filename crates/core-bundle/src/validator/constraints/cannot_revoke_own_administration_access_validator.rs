//! `CannotRevokeOwnAdministrationAccessValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/CannotRevokeOwnAdministrationAccessValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\CannotRevokeOwnAdministrationAccessValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private TokenStorageInterface $tokenStorage")
        .property("private AuthorizationCheckerInterface $authorizationChecker")
        .method(
            "__construct(\
                 TokenStorageInterface $tokenStorage, AuthorizationCheckerInterface \
                 $authorizationChecker)",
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
    this.set("tokenStorage", args[0].clone())?;
    this.set("authorizationChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint
        .is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\CannotRevokeOwnAdministrationAccess")
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\CoreBundle\Validator\Constraints\CannotRevokeOwnAdministrationAccess",
                ),
            ],
        )?);
    }
    if value.is_null() {
        return Ok(Value::Null);
    }
    if !value.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Component\Core\Model\AdminUserInterface"),
            ],
        )?);
    }
    if value.call("hasAdministrationAccess", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let logged_in_admin_user = match this.get("tokenStorage")?.call("getToken", &[])? {
        Value::Null => Value::Null,
        object => object.call("getUser", &[])?,
    };
    if !logged_in_admin_user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Ok(Value::Null);
    }
    if value.call("getId", &[])?.is_null()
        || !same(
            &value.call("getId", &[])?,
            &logged_in_admin_user.call("getId", &[])?,
        )
    {
        return Ok(Value::Null);
    }
    if !this
        .get("authorizationChecker")?
        .call("isGranted", &[&Value::from("ROLE_ADMINISTRATION_ACCESS")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("buildViolation", &[&constraint.get("message")?])?
        .call("atPath", &[&Value::from("administrationAccess")])?
        .call("addViolation", &[])?;
    Ok(Value::Null)
}
