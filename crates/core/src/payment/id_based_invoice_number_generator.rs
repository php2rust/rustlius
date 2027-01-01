//! `IdBasedInvoiceNumberGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/IdBasedInvoiceNumberGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Payment\IdBasedInvoiceNumberGenerator";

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
fn generate(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let payment = &args[1];
    php::concat(&[
        &order.call("getId", &[])?,
        &Value::from("-"),
        &payment.call("getId", &[])?,
    ])
}
