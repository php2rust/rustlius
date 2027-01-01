//! `UpdateCartEmailNotAllowedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/UpdateCartEmailNotAllowedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\UpdateCartEmailNotAllowedValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Bundle\ApiBundle\Context\UserContextInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly OrderRepositoryInterface $orderRepository")
        .property("private readonly UserContextInterface $userContext")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, UserContextInterface $userContext)",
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
    this.set("userContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\UpdateCartEmailNotAllowed"),
    ])?;
    let order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => value.get("orderTokenValue")?],
        )],
    )?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if order.call("getCustomer", &[])?.is_null() {
        return Ok(Value::Null);
    }
    if same(
        &order.call("getCustomer", &[])?.call("getEmail", &[])?,
        &value.get("email")?,
    ) {
        return Ok(Value::Null);
    }
    if !this.get("userContext")?.call("getUser", &[])?.is_null() {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
