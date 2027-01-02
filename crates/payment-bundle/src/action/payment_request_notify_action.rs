//! `PaymentRequestNotifyAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Action/PaymentRequestNotifyAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Action\PaymentRequestNotifyAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncerInterface",
            r"Sylius\Bundle\PaymentBundle\Checker\FinalizedPaymentRequestCheckerInterface",
            r"Sylius\Bundle\PaymentBundle\Processor\NotifyPayloadProcessorInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\NotifyResponseProviderInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private FinalizedPaymentRequestCheckerInterface $finalizedPaymentRequestChecker")
        .property("private NotifyPayloadProcessorInterface $notifyPayloadProcessor")
        .property("private EntityManagerInterface $paymentRequestManager")
        .property("private PaymentRequestAnnouncerInterface $paymentRequestAnnouncer")
        .property("private NotifyResponseProviderInterface $notifyResponseProvider")
        .method(
            "__construct(\
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 FinalizedPaymentRequestCheckerInterface $finalizedPaymentRequestChecker, \
                 NotifyPayloadProcessorInterface $notifyPayloadProcessor, \
                 EntityManagerInterface $paymentRequestManager, \
                 PaymentRequestAnnouncerInterface $paymentRequestAnnouncer, \
                 NotifyResponseProviderInterface $notifyResponseProvider)",
            constructor,
        )
        .method("__invoke(Request $request, string $hash): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestRepository", args[0].clone())?;
    this.set("finalizedPaymentRequestChecker", args[1].clone())?;
    this.set("notifyPayloadProcessor", args[2].clone())?;
    this.set("paymentRequestManager", args[3].clone())?;
    this.set("paymentRequestAnnouncer", args[4].clone())?;
    this.set("notifyResponseProvider", args[5].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let hash = &args[1];
    let payment_request = this
        .get("paymentRequestRepository")?
        .call("find", &[hash])?;
    if payment_request.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("No payment request found with hash \"%s\"."),
                hash,
            ])?],
        )?);
    }
    if this
        .get("finalizedPaymentRequestChecker")?
        .call("isFinal", &[&payment_request])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from(
                    "The payment request with hash \"%s\" is on a final state (state: %s).",
                ),
                hash,
                &payment_request.call("getState", &[])?,
            ])?],
        )?);
    }
    this.get("notifyPayloadProcessor")?
        .call("process", &[&payment_request, request])?;
    this.get("paymentRequestManager")?.call("flush", &[])?;
    this.get("paymentRequestAnnouncer")?
        .call("dispatchPaymentRequestCommand", &[&payment_request])?;
    this.get("notifyResponseProvider")?
        .call("provide", &[&payment_request])
}
