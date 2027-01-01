//! `ResendShipmentConfirmationEmailDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandDispatcher/ResendShipmentConfirmationEmailDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResendShipmentConfirmationEmailDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResendShipmentConfirmationEmailDispatcherInterface"])
.import(&[r"Sylius\Component\Core\Model\ShipmentInterface", r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private MessageBusInterface $messageBus")
.method("__construct(MessageBusInterface $messageBus)", constructor)
.method("dispatch(ShipmentInterface $shipment): void", dispatch)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("messageBus", args[0].clone())?;
    Ok(Value::Null)
}

/// `dispatch()`.
fn dispatch(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    this.get("messageBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\Command\ResendShipmentConfirmationEmail",
            &[&shipment.call("getId", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}
