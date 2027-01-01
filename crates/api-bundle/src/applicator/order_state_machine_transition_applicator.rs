//! `OrderStateMachineTransitionApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator/OrderStateMachineTransitionApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Applicator\OrderStateMachineTransitionApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ApiBundle\Applicator\OrderStateMachineTransitionApplicatorInterface",
        ])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(StateMachineInterface $stateMachine)",
            constructor,
        )
        .method("cancel(OrderInterface $data): OrderInterface", cancel)
        .method(
            "private applyTransition(OrderInterface $order, string $transition): void",
            apply_transition,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `cancel()`.
fn cancel(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    this.call("applyTransition", &[data, &Value::from("cancel")])?;
    Ok(data.clone())
}

/// `applyTransition()`.
fn apply_transition(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let transition = &args[1];
    if same(
        &Value::from(false),
        &this
            .get("stateMachine")?
            .call("can", &[order, &Value::from("sylius_order"), transition])?,
    ) {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\StateMachineTransitionFailedException",
            &[&Value::from("Cannot cancel the order.")],
        )?);
    }
    this.get("stateMachine")?
        .call("apply", &[order, &Value::from("sylius_order"), transition])?;
    Ok(Value::Null)
}
