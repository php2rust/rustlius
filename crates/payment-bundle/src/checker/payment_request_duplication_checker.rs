//! `PaymentRequestDuplicationChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Checker/PaymentRequestDuplicationChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Checker\PaymentRequestDuplicationChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PaymentBundle\Checker\PaymentRequestDuplicationCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
        ])
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .method(
            "__construct(PaymentRequestRepositoryInterface $paymentRequestRepository)",
            constructor,
        )
        .method(
            "hasDuplicates(PaymentRequestInterface $paymentRequest): bool",
            has_duplicates,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `hasDuplicates()`.
fn has_duplicates(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    this.get("paymentRequestRepository")?
        .call("duplicateExists", &[payment_request])
}
