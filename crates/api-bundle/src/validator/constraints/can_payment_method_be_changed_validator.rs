//! `CanPaymentMethodBeChangedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/CanPaymentMethodBeChangedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\CanPaymentMethodBeChangedValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(OrderRepositoryInterface $orderRepository)",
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
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Account\ChangePaymentMethod"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\CanPaymentMethodBeChanged"),
    ])?;
    let order = this
        .get("orderRepository")?
        .call("findOneByTokenValue", &[&value.get("orderTokenValue")?])?;
    assert::not_null(&[&order])?;
    if same(&order.call("getState", &[])?, &Value::from("cancelled")) {
        this.get("context")?
            .call("addViolation", &[&php::class_of(constraint)])?;
    }
    Ok(Value::Null)
}
