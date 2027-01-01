//! `PaymentFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Factory/PaymentFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Factory\PaymentFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Factory\PaymentFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("createNew(): PaymentInterface", create_new)
        .method(
            "createWithAmountAndCurrencyCode(int $amount, string $currency): PaymentInterface",
            create_with_amount_and_currency_code,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createWithAmountAndCurrencyCode()`.
fn create_with_amount_and_currency_code(this: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    let currency = &args[1];
    let payment = this.get("factory")?.call("createNew", &[])?;
    payment.call("setAmount", &[amount])?;
    payment.call("setCurrencyCode", &[currency])?;
    Ok(payment)
}
