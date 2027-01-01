//! `PlacedOrderCartItemsImmutableValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/PlacedOrderCartItemsImmutableValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\PlacedOrderCartItemsImmutableValidator";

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
    assert::is_true(&[&Value::from(
        php::is_a(&[
            value,
            &Value::from(r"Sylius\Bundle\ApiBundle\Command\Cart\AddItemToCart"),
        ])?
        .is_truthy()
            || php::is_a(&[
                value,
                &Value::from(r"Sylius\Bundle\ApiBundle\Command\Cart\ChangeItemQuantityInCart"),
            ])?
            .is_truthy()
            || php::is_a(&[
                value,
                &Value::from(r"Sylius\Bundle\ApiBundle\Command\Cart\RemoveItemFromCart"),
            ])?
            .is_truthy(),
    )])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\PlacedOrderCartItemsImmutable",
        ),
    ])?;
    assert::string(&[
        &value.get("orderTokenValue")?,
        &Value::from("Order token value has to be a string."),
    ])?;
    let order = this.get("orderRepository")?.call(
        "findOneWithCompletedCheckout",
        &[&value.get("orderTokenValue")?],
    )?;
    if order.is_null() {
        return Ok(Value::Null);
    }
    if same(&order.call("getState", &[])?, &Value::from("new")) {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
