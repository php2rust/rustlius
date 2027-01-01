//! `PaymentRequestProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/PaymentRequestProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\PaymentRequestProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\PaymentRequestProviderInterface"])
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Command\PaymentRequestHashAwareInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
        ])
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .method(
            "__construct(PaymentRequestRepositoryInterface $paymentRequestRepository)",
            constructor,
        )
        .method(
            "provide(PaymentRequestHashAwareInterface $command): PaymentRequestInterface",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let payment_request = this
        .get("paymentRequestRepository")?
        .call("find", &[&command.call("getHash", &[])?])?;
    if payment_request.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\PaymentRequestNotFoundException",
            &[],
        )?);
    }
    Ok(payment_request)
}
