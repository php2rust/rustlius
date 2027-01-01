//! `PaymentNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/PaymentNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\PaymentNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
        "__construct",
        &[&Value::from("Payment not found.")],
    )?;
    Ok(Value::Null)
}
