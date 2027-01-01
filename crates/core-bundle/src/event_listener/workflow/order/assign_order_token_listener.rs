//! `AssignOrderTokenListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Order/AssignOrderTokenListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\Order\AssignOrderTokenListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\TokenAssigner\OrderTokenAssignerInterface",
            r"Symfony\Component\Workflow\Event\TransitionEvent",
        ])
        .property("private OrderTokenAssignerInterface $orderTokenAssigner")
        .method(
            "__construct(OrderTokenAssignerInterface $orderTokenAssigner)",
            constructor,
        )
        .method("__invoke(TransitionEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenAssigner", args[0].clone())?;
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
    this.get("orderTokenAssigner")?
        .call("assignTokenValueIfNotSet", &[&order])?;
    Ok(Value::Null)
}
