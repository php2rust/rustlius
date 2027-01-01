//! `PaymentRequestCanceller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Canceller/PaymentRequestCanceller.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Canceller\PaymentRequestCanceller";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Canceller\PaymentRequestCancellerInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
        ])
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private StateMachineInterface $stateMachine")
        .property("private ObjectManager $objectManager")
        .property("private array $paymentRequestStatesToBeCancelled")
        .method(
            "__construct(\
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 StateMachineInterface $stateMachine, ObjectManager $objectManager, array \
                 $paymentRequestStatesToBeCancelled)",
            constructor,
        )
        .method(
            "cancelPaymentRequests(mixed $paymentId, string $paymentMethodCode): void",
            cancel_payment_requests,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestRepository", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    this.set("objectManager", args[2].clone())?;
    this.set("paymentRequestStatesToBeCancelled", args[3].clone())?;
    Ok(Value::Null)
}

/// `cancelPaymentRequests()`.
fn cancel_payment_requests(this: &Value, args: &[Value]) -> Outcome {
    let payment_id = &args[0];
    let payment_method_code = &args[1];
    let payment_requests = this.get("paymentRequestRepository")?.call(
        "findByPaymentIdAndStates",
        &[payment_id, &this.get("paymentRequestStatesToBeCancelled")?],
    )?;
    for (_, payment_request) in payment_requests.pairs()? {
        if !same(
            &payment_request
                .call("getMethod", &[])?
                .call("getCode", &[])?,
            payment_method_code,
        ) {
            this.get("stateMachine")?.call(
                "apply",
                &[
                    &payment_request,
                    &Value::from("sylius_payment_request"),
                    &Value::from("cancel"),
                ],
            )?;
            this.get("objectManager")?
                .call("persist", &[&payment_request])?;
        }
    }
    this.get("objectManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
