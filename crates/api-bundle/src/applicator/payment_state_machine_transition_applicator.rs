//! `PaymentStateMachineTransitionApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator/PaymentStateMachineTransitionApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Applicator\PaymentStateMachineTransitionApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ApiBundle\Applicator\PaymentStateMachineTransitionApplicatorInterface",
        ])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Payment\Model\PaymentInterface",
        ])
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(StateMachineInterface $stateMachine)",
            constructor,
        )
        .method(
            "complete(PaymentInterface $data): PaymentInterface",
            complete,
        )
        .method("refund(PaymentInterface $data): PaymentInterface", refund)
        .method(
            "private applyTransition(PaymentInterface $payment, string $transition): void",
            apply_transition,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `complete()`.
fn complete(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    this.call("applyTransition", &[data, &Value::from("complete")])?;
    Ok(data.clone())
}

/// `refund()`.
fn refund(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    this.call("applyTransition", &[data, &Value::from("refund")])?;
    Ok(data.clone())
}

/// `applyTransition()`.
fn apply_transition(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let transition = &args[1];
    if same(
        &Value::from(false),
        &this.get("stateMachine")?.call(
            "can",
            &[payment, &Value::from("sylius_payment"), transition],
        )?,
    ) {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\StateMachineTransitionFailedException",
            &[&php::sprintf(&[
                &Value::from("Transition \"%s\" cannot be applied on \"%s\" payment."),
                transition,
                &payment.call("getState", &[])?,
            ])?],
        )?);
    }
    this.get("stateMachine")?.call(
        "apply",
        &[payment, &Value::from("sylius_payment"), transition],
    )?;
    Ok(Value::Null)
}
