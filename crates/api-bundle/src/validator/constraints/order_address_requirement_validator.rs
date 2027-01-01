//! `OrderAddressRequirementValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/OrderAddressRequirementValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderAddressRequirementValidator";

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
    if !constraint.is_a(r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderAddressRequirement") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderAddressRequirement",
                ),
            ],
        )?);
    }
    if !value.is_a(r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[
                value,
                &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart"),
            ],
        )?);
    }
    if value.get("billingAddress")?.is_null() && value.get("shippingAddress")?.is_null() {
        return Ok(Value::Null);
    }
    let order = this
        .get("orderRepository")?
        .call("findCartByTokenValue", &[&value.get("orderTokenValue")?])?;
    let channel = match order.clone() {
        Value::Null => Value::Null,
        object => object.call("getChannel", &[])?,
    };
    if channel.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ChannelNotFoundException",
            &[],
        )?);
    }
    let list = if channel
        .call("isShippingAddressInCheckoutRequired", &[])?
        .is_truthy()
    {
        Value::from(php_array!["shippingAddress", "shipping address"])
    } else {
        Value::from(php_array!["billingAddress", "billing address"])
    };
    let property = list.item(&Value::from(0))?;
    let address_name = list.item(&Value::from(1))?;
    if value.get(&property.text()?)?.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("message")?,
                &Value::from(php_array!["%addressName%" => address_name.clone()]),
            ],
        )?;
    }
    Ok(Value::Null)
}
