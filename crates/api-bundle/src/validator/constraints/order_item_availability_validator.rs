//! `OrderItemAvailabilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/OrderItemAvailabilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderItemAvailabilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly OrderRepositoryInterface $orderRepository")
        .property("private readonly AvailabilityCheckerInterface $availabilityChecker")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, AvailabilityCheckerInterface \
                 $availabilityChecker)",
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
    this.set("availabilityChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\CompleteOrder"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderItemAvailability"),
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
    for (_, order_item) in order.call("getItems", &[])?.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if !this
            .get("availabilityChecker")?
            .call(
                "isStockSufficient",
                &[&variant, &order_item.call("getQuantity", &[])?],
            )?
            .is_truthy()
        {
            this.get("context")?.call(
                "addViolation",
                &[
                    &constraint.get("message")?,
                    &Value::from(
                        php_array!["%productVariantName%" => variant.call("getName", &[])?],
                    ),
                ],
            )?;
        }
    }
    Ok(Value::Null)
}
