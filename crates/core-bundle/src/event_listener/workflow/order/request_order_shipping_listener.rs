//! `RequestOrderShippingListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Order/RequestOrderShippingListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\Order\RequestOrderShippingListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Symfony\Component\Workflow\Event\CompletedEvent",
        ])
        .property("private StateMachineInterface $compositeStateMachine")
        .method(
            "__construct(StateMachineInterface $compositeStateMachine)",
            constructor,
        )
        .method("__invoke(CompletedEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("compositeStateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if this
        .get("compositeStateMachine")?
        .call(
            "can",
            &[
                &order,
                &Value::from("sylius_order_shipping"),
                &Value::from("request_shipping"),
            ],
        )?
        .is_truthy()
    {
        this.get("compositeStateMachine")?.call(
            "apply",
            &[
                &order,
                &Value::from("sylius_order_shipping"),
                &Value::from("request_shipping"),
            ],
        )?;
    }
    Ok(Value::Null)
}
