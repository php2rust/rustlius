//! `PaymentStateFlashHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Handler/PaymentStateFlashHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Handler\PaymentStateFlashHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Handler\PaymentStateFlashHandlerInterface",
        ])
        .import(&[r"Symfony\Component\HttpFoundation\Request"])
        .property("private string $format")
        .method(
            "__construct(string $format = 'sylius.payment.%s')",
            constructor,
        )
        .method("handle(Request $request, string $state): void", handle)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("format", args[0].clone())?;
    Ok(Value::Null)
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let state = &args[1];
    if !request.call("hasSession", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let session = request.call("getSession", &[])?;
    if !same(&Value::from("new"), state) {
        session.call("getFlashBag", &[])?.call(
            "add",
            &[
                &Value::from("info"),
                &php::sprintf(&[&this.get("format")?, state])?,
            ],
        )?;
    }
    Ok(Value::Null)
}
