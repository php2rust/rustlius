//! `OrderStateResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/StateResolver/OrderStateResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\StateResolver\OrderStateResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\StateResolver\StateResolverInterface"])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(StateMachineInterface $stateMachine)",
            constructor,
        )
        .method("resolve(OrderInterface $order): void", resolve)
        .method(
            "private canOrderBeFulfilled(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): bool",
            can_order_be_fulfilled,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if this.call("canOrderBeFulfilled", &[order])?.is_truthy()
        && this
            .get("stateMachine")?
            .call(
                "can",
                &[order, &Value::from("sylius_order"), &Value::from("fulfill")],
            )?
            .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[order, &Value::from("sylius_order"), &Value::from("fulfill")],
        )?;
    }
    Ok(Value::Null)
}

/// `canOrderBeFulfilled()`.
fn can_order_be_fulfilled(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    Ok(Value::from(
        (same(&Value::from("paid"), &order.call("getPaymentState", &[])?)
            || same(
                &Value::from("partially_refunded"),
                &order.call("getPaymentState", &[])?,
            ))
            && same(
                &Value::from("shipped"),
                &order.call("getShippingState", &[])?,
            ),
    ))
}
