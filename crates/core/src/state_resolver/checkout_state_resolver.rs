//! `CheckoutStateResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/StateResolver/CheckoutStateResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\StateResolver\CheckoutStateResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Order\StateResolver\StateResolverInterface"])
.import(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface", r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionRequirementCheckerInterface", r"Sylius\Component\Core\Checker\OrderShippingMethodSelectionRequirementCheckerInterface", r"Sylius\Component\Order\Model\OrderInterface"])
.property("private StateMachineInterface $stateMachine")
.property("private OrderPaymentMethodSelectionRequirementCheckerInterface $orderPaymentMethodSelectionRequirementChecker")
.property("private OrderShippingMethodSelectionRequirementCheckerInterface $orderShippingMethodSelectionRequirementChecker")
.method("__construct(\
                 StateMachineInterface $stateMachine, \
                 OrderPaymentMethodSelectionRequirementCheckerInterface \
                 $orderPaymentMethodSelectionRequirementChecker, \
                 OrderShippingMethodSelectionRequirementCheckerInterface \
                 $orderShippingMethodSelectionRequirementChecker)", constructor)
.method("resolve(OrderInterface $order): void", resolve)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    this.set(
        "orderPaymentMethodSelectionRequirementChecker",
        args[1].clone(),
    )?;
    this.set(
        "orderShippingMethodSelectionRequirementChecker",
        args[2].clone(),
    )?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !this
        .get("orderShippingMethodSelectionRequirementChecker")?
        .call("isShippingMethodSelectionRequired", &[order])?
        .is_truthy()
        && this
            .get("stateMachine")?
            .call(
                "can",
                &[
                    order,
                    &Value::from("sylius_order_checkout"),
                    &Value::from("skip_shipping"),
                ],
            )?
            .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[
                order,
                &Value::from("sylius_order_checkout"),
                &Value::from("skip_shipping"),
            ],
        )?;
    }
    if !this
        .get("orderPaymentMethodSelectionRequirementChecker")?
        .call("isPaymentMethodSelectionRequired", &[order])?
        .is_truthy()
        && this
            .get("stateMachine")?
            .call(
                "can",
                &[
                    order,
                    &Value::from("sylius_order_checkout"),
                    &Value::from("skip_payment"),
                ],
            )?
            .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[
                order,
                &Value::from("sylius_order_checkout"),
                &Value::from("skip_payment"),
            ],
        )?;
    }
    Ok(Value::Null)
}
