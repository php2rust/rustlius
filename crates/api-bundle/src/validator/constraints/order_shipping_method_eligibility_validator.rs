//! `OrderShippingMethodEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/OrderShippingMethodEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderShippingMethodEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Validator\ConstraintValidator")
.import(&[r"Sylius\Component\Core\Repository\OrderRepositoryInterface", r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface", r"Symfony\Component\Validator\Constraint"])
.property("private readonly OrderRepositoryInterface $orderRepository")
.property("private readonly ShippingMethodEligibilityCheckerInterface $eligibilityChecker")
.method("__construct(\
                 OrderRepositoryInterface $orderRepository, \
                 ShippingMethodEligibilityCheckerInterface $eligibilityChecker)", constructor)
.method("validate(mixed $value, Constraint $constraint): void", validate)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("eligibilityChecker", args[1].clone())?;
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
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderShippingMethodEligibility",
        ),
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
    for (_, shipment) in order.call("getShipments", &[])?.pairs()? {
        let shipping_method = shipment.call("getMethod", &[])?;
        if !shipping_method.call("isEnabled", &[])?.is_truthy()
            || !shipping_method
                .call("getChannels", &[])?
                .call("contains", &[&order.call("getChannel", &[])?])?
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
            .get("eligibilityChecker")?
            .call("isEligible", &[&shipment, &shipping_method])?
            .is_truthy()
        {
            this.get("context")?.call(
                "addViolation",
                &[
                    &constraint.call("getMessage", &[])?,
                    &Value::from(
                        php_array!["%shippingMethodName%" => shipping_method.call("getName", &[])?],
                    ),
                ],
            )?;
        }
    }
    Ok(Value::Null)
}
