//! `CapturePaymentRequestHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandHandler/Offline/CapturePaymentRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\CommandHandler\Offline\CapturePaymentRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\PaymentBundle\Command\Offline\CapturePaymentRequest",
            r"Sylius\Bundle\PaymentBundle\Provider\PaymentRequestProviderInterface",
        ])
        .property("private PaymentRequestProviderInterface $paymentRequestProvider")
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(\
                 PaymentRequestProviderInterface $paymentRequestProvider, StateMachineInterface \
                 $stateMachine)",
            constructor,
        )
        .method(
            "__invoke(CapturePaymentRequest $capturePaymentRequest): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestProvider", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let capture_payment_request = &args[0];
    let payment_request = this
        .get("paymentRequestProvider")?
        .call("provide", &[capture_payment_request])?;
    this.get("stateMachine")?.call(
        "apply",
        &[
            &payment_request,
            &Value::from("sylius_payment_request"),
            &Value::from("complete"),
        ],
    )?;
    Ok(Value::Null)
}
