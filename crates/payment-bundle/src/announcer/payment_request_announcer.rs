//! `PaymentRequestAnnouncer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Announcer/PaymentRequestAnnouncer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncerInterface"])
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Checker\FinalizedPaymentRequestCheckerInterface",
            r"Sylius\Bundle\PaymentBundle\CommandProvider\PaymentRequestCommandProviderInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private FinalizedPaymentRequestCheckerInterface $finalizedPaymentRequestChecker")
        .property("private PaymentRequestCommandProviderInterface $paymentRequestCommandProvider")
        .property("private MessageBusInterface $commandBus")
        .method(
            "__construct(\
                 FinalizedPaymentRequestCheckerInterface $finalizedPaymentRequestChecker, \
                 PaymentRequestCommandProviderInterface $paymentRequestCommandProvider, \
                 MessageBusInterface $commandBus)",
            constructor,
        )
        .method(
            "dispatchPaymentRequestCommand(PaymentRequestInterface $paymentRequest): void",
            dispatch_payment_request_command,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("finalizedPaymentRequestChecker", args[0].clone())?;
    this.set("paymentRequestCommandProvider", args[1].clone())?;
    this.set("commandBus", args[2].clone())?;
    Ok(Value::Null)
}

/// `dispatchPaymentRequestCommand()`.
fn dispatch_payment_request_command(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    if this
        .get("finalizedPaymentRequestChecker")?
        .call("isFinal", &[payment_request])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("commandBus")?.call(
        "dispatch",
        &[&this
            .get("paymentRequestCommandProvider")?
            .call("provide", &[payment_request])?],
    )?;
    Ok(Value::Null)
}
