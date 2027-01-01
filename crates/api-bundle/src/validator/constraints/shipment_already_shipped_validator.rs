//! `ShipmentAlreadyShippedValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ShipmentAlreadyShippedValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShipmentAlreadyShippedValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ShipmentRepositoryInterface $shipmentRepository")
        .method(
            "__construct(ShipmentRepositoryInterface $shipmentRepository)",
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
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\ShipmentAlreadyShipped"),
    ])?;
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\ShipShipment"),
    ])?;
    let shipment = this
        .get("shipmentRepository")?
        .call("find", &[&value.get("shipmentId")?])?;
    if same(&shipment.call("getState", &[])?, &Value::from("shipped")) {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
