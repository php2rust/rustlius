//! `UpdatePaymentRequestHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Payment/UpdatePaymentRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Payment\UpdatePaymentRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Payment\UpdatePaymentRequest",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
        ])
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .method(
            "__construct(PaymentRequestRepositoryInterface $paymentRequestRepository)",
            constructor,
        )
        .method(
            "__invoke(UpdatePaymentRequest $updatePaymentRequest): PaymentRequestInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let update_payment_request = &args[0];
    let payment_request = this
        .get("paymentRequestRepository")?
        .call("find", &[&update_payment_request.get("hash")?])?;
    if payment_request.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\PaymentRequestNotFoundException",
            &[],
        )?);
    }
    payment_request.call("setPayload", &[&update_payment_request.get("payload")?])?;
    Ok(payment_request)
}
