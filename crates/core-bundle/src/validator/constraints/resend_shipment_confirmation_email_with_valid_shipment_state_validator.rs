//! `ResendShipmentConfirmationEmailWithValidShipmentStateValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ResendShipmentConfirmationEmailWithValidShipmentStateValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\ResendShipmentConfirmationEmailWithValidShipmentStateValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private RepositoryInterface $shipmentRepository")
        .method(
            "__construct(RepositoryInterface $shipmentRepository)",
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
    if !value.is_a(r"Sylius\Bundle\CoreBundle\Command\ResendShipmentConfirmationEmail") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Bundle\CoreBundle\Command\ResendShipmentConfirmationEmail"),
            ],
        )?);
    }
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ResendShipmentConfirmationEmailWithValidShipmentState") {
return Err(php::exception(r"Symfony\Component\Validator\Exception\UnexpectedTypeException", &[constraint, &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ResendShipmentConfirmationEmailWithValidShipmentState")])?);
}
    let shipment = this.get("shipmentRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["id" => value.get("shipmentId")?])],
    )?;
    if shipment.is_null() {
        return Ok(Value::Null);
    }
    if !same(&shipment.call("getState", &[])?, &Value::from("shipped")) {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("message")?,
                &Value::from(php_array!["%state%" => shipment.call("getState", &[])?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
