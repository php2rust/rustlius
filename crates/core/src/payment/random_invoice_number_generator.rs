//! `RandomInvoiceNumberGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/RandomInvoiceNumberGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Payment\RandomInvoiceNumberGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Payment\InvoiceNumberGeneratorInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Payment\Model\PaymentInterface",
        ])
        .method(
            "generate(OrderInterface $order, PaymentInterface $payment): string",
            generate,
        )
        .register();
}

/// `generate()`.
fn generate(_: &Value, _: &[Value]) -> Outcome {
    php::concat(&[
        &php::random_int(&[&Value::from(1), &Value::from(100_000)])?,
        &Value::from("-"),
        &php::random_int(&[&Value::from(1), &Value::from(100_000)])?,
    ])
}
