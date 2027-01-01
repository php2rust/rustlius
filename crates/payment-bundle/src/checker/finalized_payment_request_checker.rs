//! `FinalizedPaymentRequestChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Checker/FinalizedPaymentRequestChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Checker\FinalizedPaymentRequestChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PaymentBundle\Checker\FinalizedPaymentRequestCheckerInterface",
        ])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(StateMachineInterface $stateMachine)",
            constructor,
        )
        .method(
            "isFinal(PaymentRequestInterface $paymentRequest): bool",
            is_final,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `isFinal()`.
fn is_final(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    Ok(Value::from(
        this.get("stateMachine")?
            .call(
                "getTransitionFromState",
                &[
                    payment_request,
                    &Value::from("sylius_payment_request"),
                    &payment_request.call("getState", &[])?,
                ],
            )?
            .is_null(),
    ))
}
