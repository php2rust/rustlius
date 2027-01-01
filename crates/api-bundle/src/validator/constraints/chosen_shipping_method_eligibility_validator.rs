//! `ChosenShippingMethodEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChosenShippingMethodEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenShippingMethodEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface",
            r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface",
            r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly ShipmentRepositoryInterface $shipmentRepository")
        .property("private readonly ShippingMethodRepositoryInterface $shippingMethodRepository")
        .property("private readonly ShippingMethodsResolverInterface $shippingMethodsResolver")
        .method(
            "__construct(\
                 ShipmentRepositoryInterface $shipmentRepository, \
                 ShippingMethodRepositoryInterface $shippingMethodRepository, \
                 ShippingMethodsResolverInterface $shippingMethodsResolver)",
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
    this.set("shipmentRepository", args[0].clone())?;
    this.set("shippingMethodRepository", args[1].clone())?;
    this.set("shippingMethodsResolver", args[2].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\ChooseShippingMethod"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenShippingMethodEligibility",
        ),
    ])?;
    let shipping_method = this.get("shippingMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => value.get("shippingMethodCode")?],
        )],
    )?;
    if shipping_method.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("notFoundMessage")?,
                &Value::from(php_array!["%code%" => value.get("shippingMethodCode")?]),
            ],
        )?;
        return Ok(Value::Null);
    }
    let shipment = this
        .get("shipmentRepository")?
        .call("find", &[&value.get("shipmentId")?])?;
    if shipment.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[&constraint.get("shipmentNotFoundMessage")?],
        )?;
        return Ok(Value::Null);
    }
    let order = shipment.call("getOrder", &[])?;
    if order.call("getShippingAddress", &[])?.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[&constraint.get("shippingAddressNotFoundMessage")?],
        )?;
    }
    if !php::in_array(&[
        &shipping_method,
        &this
            .get("shippingMethodsResolver")?
            .call("getSupportedMethods", &[&shipment])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("message")?,
                &Value::from(php_array!["%name%" => shipping_method.call("getName", &[])?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
