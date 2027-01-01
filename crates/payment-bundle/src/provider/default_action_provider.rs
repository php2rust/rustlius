//! `DefaultActionProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/DefaultActionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\DefaultActionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\DefaultActionProviderInterface"])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface",
        ])
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
        .property("private string $defaultAction")
        .method(
            "__construct(\
                 PaymentMethodRepositoryInterface $paymentMethodRepository, string \
                 $defaultAction)",
            constructor,
        )
        .method(
            "getAction(PaymentRequestInterface $paymentRequest): string",
            get_action,
        )
        .method(
            "getActionFromPaymentMethodCode(\
                 string $paymentMethodCode, ?string $defaultAction = null): string",
            get_action_from_payment_method_code,
        )
        .method(
            "getActionFromPaymentMethod(\
                 PaymentMethodInterface $paymentMethod, ?string $defaultAction = null): string",
            get_action_from_payment_method,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    this.set("defaultAction", args[1].clone())?;
    Ok(Value::Null)
}

/// `getAction()`.
fn get_action(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let payment_method = payment_request.call("getMethod", &[])?;
    this.call(
        "getActionFromPaymentMethod",
        &[&payment_method, &payment_request.call("getAction", &[])?],
    )
}

/// `getActionFromPaymentMethodCode()`.
fn get_action_from_payment_method_code(this: &Value, args: &[Value]) -> Outcome {
    let payment_method_code = &args[0];
    let default_action = &args[1];
    let payment_method = this.get("paymentMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => payment_method_code.clone()],
        )],
    )?;
    if payment_method.is_null() {
        return Ok(match default_action.clone() {
            Value::Null => this.get("defaultAction")?,
            value => value,
        });
    }
    this.call(
        "getActionFromPaymentMethod",
        &[&payment_method, default_action],
    )
}

/// `getActionFromPaymentMethod()`.
fn get_action_from_payment_method(this: &Value, args: &[Value]) -> Outcome {
    let payment_method = &args[0];
    let default_action = &args[1];
    let gateway_config = payment_method.call("getGatewayConfig", &[])?;
    let authorize = match gateway_config
        .call("getConfig", &[])?
        .item(&Value::from("use_authorize"))?
    {
        Value::Null => Value::from(false),
        value => value,
    };
    Ok(if authorize.is_truthy() {
        "authorize".into()
    } else {
        match default_action.clone() {
            Value::Null => this.get("defaultAction")?,
            value => value,
        }
    })
}
