//! `PayumTokenFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Factory/PayumTokenFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\PaymentRequest\Factory\PayumTokenFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PayumBundle\PaymentRequest\Factory\PayumTokenFactoryInterface",
        ])
        .import(&[
            r"Payum\Core\Payum",
            r"Payum\Core\Security\TokenInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .property("private Payum $payum")
        .method("__construct(Payum $payum)", constructor)
        .method(
            "createNew(PaymentRequestInterface $paymentRequest): TokenInterface",
            create_new,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payum", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let payment = payment_request.call("getPayment", &[])?;
    let payment_method = payment_request.call("getMethod", &[])?;
    let gateway_config = payment_method.call("getGatewayConfig", &[])?;
    assert::not_null(&[
        &gateway_config,
        &php::sprintf(&[
            &Value::from("Gateway config of the payment method (code %s) cannot be null."),
            &payment_method.call("getCode", &[])?,
        ])?,
    ])?;
    let gateway_name = gateway_config.call("getGatewayName", &[])?;
    let payload = payment_request.call("getPayload", &[])?;
    if payload.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\InvalidPaymentRequestPayloadException",
            &[&Value::from(
                "Payload of the payment request cannot be null.",
            )],
        )?);
    }
    let target_path = match payload.item(&Value::from("target_path"))? {
        Value::Null => Value::Null,
        value => value,
    };
    if target_path.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\InvalidPaymentRequestPayloadException",
            &[&Value::from(
                "The target path of the payment request cannot be null.",
            )],
        )?);
    }
    let target_path_parameters = match payload.item(&Value::from("target_path_parameters"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let after_path = match payload.item(&Value::from("after_path"))? {
        Value::Null => Value::Null,
        value => value,
    };
    if after_path.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\InvalidPaymentRequestPayloadException",
            &[&Value::from(
                "The after path of the payment request cannot be null.",
            )],
        )?);
    }
    let after_path_parameters = match payload.item(&Value::from("after_path_parameters"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    this.get("payum")?.call("getTokenFactory", &[])?.call(
        "createToken",
        &[
            &gateway_name,
            &payment,
            &target_path,
            &target_path_parameters,
            &after_path,
            &after_path_parameters,
        ],
    )
}
