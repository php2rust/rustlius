//! `NotifyResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/NotifyResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\NotifyResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\NotifyResponseProviderInterface"])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "provide(PaymentRequestInterface $paymentRequest): Response",
            provide,
        )
        .register();
}

/// `provide()`.
fn provide(_: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&Value::from(""), &Value::from(204)],
    )
}
