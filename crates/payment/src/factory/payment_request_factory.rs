//! `PaymentRequestFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Factory/PaymentRequestFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Factory\PaymentRequestFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Factory\PaymentRequestFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .property("private string $className")
        .method("__construct(string $className)", constructor)
        .method("createNew(): object", create_new)
        .method(
            "create(\
                 PaymentInterface $payment, PaymentMethodInterface $paymentMethod): \
                 PaymentRequestInterface",
            create,
        )
        .method(
            "createFromPaymentRequest(\
                 PaymentRequestInterface $paymentRequest): PaymentRequestInterface",
            create_from_payment_request,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("className", args[0].clone())?;
    let class_name = &args[0];
    if !php::is_a(&[
        class_name,
        &Value::from(r"Sylius\Component\Payment\Model\PaymentRequestInterface"),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Err(php::exception(
            "DomainException",
            &[&php::sprintf(&[
                &Value::from("This factory requires %s or its descendant to be used as resource"),
                &Value::from(r"Sylius\Component\Payment\Model\PaymentRequestInterface"),
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"Sylius\Resource\Exception\UnsupportedMethodException",
        &[&Value::from("createNew")],
    )?)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let payment_method = &args[1];
    construct(&this.get("className")?.text()?, &[payment, payment_method])
}

/// `createFromPaymentRequest()`.
fn create_from_payment_request(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    this.call(
        "create",
        &[
            &payment_request.call("getPayment", &[])?,
            &payment_request.call("getMethod", &[])?,
        ],
    )
}
