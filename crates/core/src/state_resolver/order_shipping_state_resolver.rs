//! `OrderShippingStateResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/StateResolver/OrderShippingStateResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\StateResolver\OrderShippingStateResolver";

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
            "private countOrderShipmentsInState(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order, string \
                 $shipmentState): int",
            count_order_shipments_in_state,
        )
        .method(
            "private allShipmentsInStateButOrderStateNotUpdated(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order, string \
                 $shipmentState, string $orderShippingState): bool",
            all_shipments_in_state_but_order_state_not_updated,
        )
        .method(
            "private isPartiallyShippedButOrderStateNotUpdated(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): bool",
            is_partially_shipped_but_order_state_not_updated,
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
    if same(
        &Value::from("shipped"),
        &order.call("getShippingState", &[])?,
    ) {
        return Ok(Value::Null);
    }
    if this
        .call(
            "allShipmentsInStateButOrderStateNotUpdated",
            &[order, &Value::from("shipped"), &Value::from("shipped")],
        )?
        .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[
                order,
                &Value::from("sylius_order_shipping"),
                &Value::from("ship"),
            ],
        )?;
    }
    if this
        .call("isPartiallyShippedButOrderStateNotUpdated", &[order])?
        .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[
                order,
                &Value::from("sylius_order_shipping"),
                &Value::from("partially_ship"),
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `countOrderShipmentsInState()`.
fn count_order_shipments_in_state(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let shipment_state = &args[1];
    let shipments = order.call("getShipments", &[])?;
    shipments
        .call(
            "filter",
            &[&{
                let shipment_state = shipment_state.clone();
                php::closure(move |args| {
                    let shipment = &args[0];
                    Ok(Value::from(same(
                        &shipment.call("getState", &[])?,
                        &shipment_state,
                    )))
                })
            }],
        )?
        .call("count", &[])
}

/// `allShipmentsInStateButOrderStateNotUpdated()`.
fn all_shipments_in_state_but_order_state_not_updated(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let shipment_state = &args[1];
    let order_shipping_state = &args[2];
    let shipment_in_state_amount =
        this.call("countOrderShipmentsInState", &[order, shipment_state])?;
    let shipment_amount = order.call("getShipments", &[])?.call("count", &[])?;
    Ok(Value::from(
        same(&shipment_amount, &shipment_in_state_amount)
            && !same(order_shipping_state, &order.call("getShippingState", &[])?),
    ))
}

/// `isPartiallyShippedButOrderStateNotUpdated()`.
fn is_partially_shipped_but_order_state_not_updated(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let shipment_in_shipped_state_amount = this.call(
        "countOrderShipmentsInState",
        &[order, &Value::from("shipped")],
    )?;
    let shipment_amount = order.call("getShipments", &[])?.call("count", &[])?;
    Ok(Value::from(
        !ops::less(&shipment_in_shipped_state_amount, &Value::from(1))
            && ops::less(&shipment_in_shipped_state_amount, &shipment_amount)
            && !same(
                &Value::from("partially_shipped"),
                &order.call("getShippingState", &[])?,
            ),
    ))
}
