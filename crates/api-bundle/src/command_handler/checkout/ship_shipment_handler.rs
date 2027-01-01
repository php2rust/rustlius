//! `ShipShipmentHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/ShipShipmentHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\ShipShipmentHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\ApiBundle\Command\Checkout\ShipShipment",
            r"Sylius\Component\Core\Model\ShipmentInterface",
            r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private ShipmentRepositoryInterface $shipmentRepository")
        .property("private StateMachineInterface $stateMachine")
        .property("private MessageBusInterface $eventBus")
        .method(
            "__construct(\
                 ShipmentRepositoryInterface $shipmentRepository, StateMachineInterface \
                 $stateMachine, MessageBusInterface $eventBus)",
            constructor,
        )
        .method(
            "__invoke(ShipShipment $shipShipment): ShipmentInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shipmentRepository", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    this.set("eventBus", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let ship_shipment = &args[0];
    let shipment = this
        .get("shipmentRepository")?
        .call("find", &[&ship_shipment.get("shipmentId")?])?;
    assert::not_null(&[&shipment, &Value::from("Shipment has not been found.")])?;
    if !ship_shipment.get("trackingCode")?.is_null() {
        shipment.call("setTracking", &[&ship_shipment.get("trackingCode")?])?;
    }
    assert::is_true(&[
        &this.get("stateMachine")?.call(
            "can",
            &[
                &shipment,
                &Value::from("sylius_shipment"),
                &Value::from("ship"),
            ],
        )?,
        &Value::from("This shipment cannot be completed."),
    ])?;
    this.get("stateMachine")?.call(
        "apply",
        &[
            &shipment,
            &Value::from("sylius_shipment"),
            &Value::from("ship"),
        ],
    )?;
    this.get("eventBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Command\Checkout\SendShipmentConfirmationEmail",
                &[&ship_shipment.get("shipmentId")?],
            )?,
            &Value::from(php_array![construct(
                r"Symfony\Component\Messenger\Stamp\DispatchAfterCurrentBusStamp",
                &[]
            )?]),
        ],
    )?;
    Ok(shipment)
}
