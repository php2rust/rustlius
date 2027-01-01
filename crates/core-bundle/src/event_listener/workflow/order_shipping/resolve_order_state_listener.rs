//! `ResolveOrderStateListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderShipping/ResolveOrderStateListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\OrderShipping\ResolveOrderStateListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Order\StateResolver\StateResolverInterface",
            r"Symfony\Component\Workflow\Event\CompletedEvent",
        ])
        .property("private StateResolverInterface $orderStateResolver")
        .method(
            "__construct(StateResolverInterface $orderStateResolver)",
            constructor,
        )
        .method("__invoke(CompletedEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderStateResolver", args[0].clone())?;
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
    this.get("orderStateResolver")?.call("resolve", &[&order])?;
    Ok(Value::Null)
}
