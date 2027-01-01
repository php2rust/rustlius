//! `ResendOrderConfirmationEmailWithValidOrderStateValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ResendOrderConfirmationEmailWithValidOrderStateValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\ResendOrderConfirmationEmailWithValidOrderStateValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private RepositoryInterface $orderRepository")
        .property("private array $orderStatesToAllowResendingConfirmationEmail")
        .method(
            "__construct(\
                 RepositoryInterface $orderRepository, array \
                 $orderStatesToAllowResendingConfirmationEmail)",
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
    this.set("orderRepository", args[0].clone())?;
    this.set(
        "orderStatesToAllowResendingConfirmationEmail",
        args[1].clone(),
    )?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !value.is_a(r"Sylius\Bundle\CoreBundle\Command\ResendOrderConfirmationEmail") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Bundle\CoreBundle\Command\ResendOrderConfirmationEmail"),
            ],
        )?);
    }
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ResendOrderConfirmationEmailWithValidOrderState") {
return Err(php::exception(r"Symfony\Component\Validator\Exception\UnexpectedTypeException", &[constraint, &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ResendOrderConfirmationEmailWithValidOrderState")])?);
}
    let order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => value.get("orderTokenValue")?],
        )],
    )?;
    if order.is_null() {
        return Ok(Value::Null);
    }
    if !php::in_array(&[
        &order.call("getState", &[])?,
        &this.get("orderStatesToAllowResendingConfirmationEmail")?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("message")?,
                &Value::from(php_array!["%state%" => order.call("getState", &[])?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
