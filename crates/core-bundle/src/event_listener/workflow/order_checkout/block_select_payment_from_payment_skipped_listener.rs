//! `BlockSelectPaymentFromPaymentSkippedListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderCheckout/BlockSelectPaymentFromPaymentSkippedListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\Workflow\OrderCheckout\BlockSelectPaymentFromPaymentSkippedListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionAvailabilityCheckerInterface", r"Symfony\Component\Workflow\Event\GuardEvent"])
.property("private OrderPaymentMethodSelectionAvailabilityCheckerInterface $orderPaymentMethodSelectionAvailabilityChecker")
.method("__construct(\
                 OrderPaymentMethodSelectionAvailabilityCheckerInterface \
                 $orderPaymentMethodSelectionAvailabilityChecker)", constructor)
.method("__invoke(GuardEvent $event): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set(
        "orderPaymentMethodSelectionAvailabilityChecker",
        args[0].clone(),
    )?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event
        .call("getMarking", &[])?
        .call("has", &[&Value::from("payment_skipped")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !this
        .get("orderPaymentMethodSelectionAvailabilityChecker")?
        .call("isPaymentMethodSelectionAvailable", &[&order])?
        .is_truthy()
    {
        event.call(
            "setBlocked",
            &[
                &Value::from(true),
                &Value::from(
                    "Payment method selection is not allowed for an order with zero total.",
                ),
            ],
        )?;
    }
    Ok(Value::Null)
}
