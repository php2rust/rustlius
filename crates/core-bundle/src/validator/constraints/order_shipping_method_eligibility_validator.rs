//! `OrderShippingMethodEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/OrderShippingMethodEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\OrderShippingMethodEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Validator\ConstraintValidator")
.import(&[r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface", r"Symfony\Component\Validator\Constraint"])
.property("private ShippingMethodEligibilityCheckerInterface $methodEligibilityChecker")
.method("__construct(ShippingMethodEligibilityCheckerInterface $methodEligibilityChecker)", constructor)
.method("validate(mixed $value, Constraint $constraint): void", validate)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("methodEligibilityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\CoreBundle\Validator\Constraints\OrderShippingMethodEligibility",
        ),
    ])?;
    let shipments = value.call("getShipments", &[])?;
    if shipments.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, shipment) in shipments.pairs()? {
        let shipping_method = shipment.call("getMethod", &[])?;
        if shipping_method.is_null() {
            continue;
        }
        if !shipping_method.call("isEnabled", &[])?.is_truthy()
            || !shipping_method
                .call("getChannels", &[])?
                .call("contains", &[&value.call("getChannel", &[])?])?
                .is_truthy()
        {
            this.get("context")?.call(
                "addViolation",
                &[
                    &constraint.call("getMethodNotAvailableMessage", &[])?,
                    &Value::from(
                        php_array!["%shippingMethodName%" => shipping_method.call("getName", &[])?],
                    ),
                ],
            )?;
            continue;
        }
        if !this
            .get("methodEligibilityChecker")?
            .call("isEligible", &[&shipment, &shipping_method])?
            .is_truthy()
        {
            this.get("context")?.call("addViolation", &[&constraint.call("getMessage", &[])?, &Value::from(php_array!["%shippingMethodName%" => shipment.call("getMethod", &[])?.call("getName", &[])?])])?;
        }
    }
    Ok(Value::Null)
}
