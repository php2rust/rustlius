//! `Payment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Payment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Payment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Payment\Model\Payment")
        .implements(&[
            r"Sylius\Component\Core\Model\PaymentInterface",
            r"Sylius\Component\Order\Model\OrderAwareInterface",
        ])
        .property("protected $order")
        .method(
            r"getOrder(): ?\Sylius\Component\Order\Model\OrderInterface",
            get_order,
        )
        .setter(
            r"setOrder(?\Sylius\Component\Order\Model\OrderInterface $order): void",
            "order",
        )
        .register();
}

/// `getOrder()`.
fn get_order(this: &Value, _: &[Value]) -> Outcome {
    assert::is_instance_of(&[
        &this.get("order")?,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("order")
}
