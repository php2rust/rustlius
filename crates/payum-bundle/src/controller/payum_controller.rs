//! `PayumController`.
//!
//! Upstream: payum/payum-bundle/Controller/PayumController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Controller\PayumController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Symfony\Bundle\FrameworkBundle\Controller\AbstractController")
        .uses(crate::traits::controller::controller)
        .import(&[r"Payum\Core\Payum"])
        .property("protected ?Payum $payum = null")
        .method("__construct(?Payum $payum = null)", constructor)
        .method("protected getPayum()", get_payum)
        .method(
            "protected getHttpRequestVerifier()",
            get_http_request_verifier,
        )
        .method("protected getTokenFactory()", get_token_factory)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let payum = &args[0];
    if payum.is_null() {
        php::trigger_error(&[
            &php::sprintf(&[
                &Value::from(
                    "%s requires an instance of %s as the first argument. Not passing this object \
                 is deprecated and it will be required in payum/payum-bundle 3.0.",
                ),
                &Value::from(r"Payum\Bundle\PayumBundle\Controller\PayumController::__construct"),
                &Value::from(r"Payum\Core\Payum"),
            ])?,
            &Value::from(16384),
        ])?;
    }
    this.set("payum", payum.clone())?;
    Ok(Value::Null)
}

/// `getPayum()`, without the deprecation for a class that is not of the bundle.
fn get_payum(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("payum")? {
        Value::Null => this
            .get("container")?
            .call("get", &[&Value::from("payum")])?,
        value => value,
    })
}

/// `getHttpRequestVerifier()`.
fn get_http_request_verifier(this: &Value, _: &[Value]) -> Outcome {
    php::trigger_error(&[
        &php::sprintf(&[
            &Value::from(
                "The method %s is deprecated since 2.5 and will be removed in 3.0. Use \
                 $this->payum->getHttpRequestVerifier() instead",
            ),
            &Value::from(
                r"Payum\Bundle\PayumBundle\Controller\PayumController::getHttpRequestVerifier",
            ),
        ])?,
        &Value::from(16384),
    ])?;
    this.call("getPayum", &[])?
        .call("getHttpRequestVerifier", &[])
}

/// `getTokenFactory()`.
fn get_token_factory(this: &Value, _: &[Value]) -> Outcome {
    php::trigger_error(&[
        &php::sprintf(&[
            &Value::from(
                "The method %s is deprecated since 2.5 and will be removed in 3.0. Use \
                 $this->payum->getTokenFactory() instead",
            ),
            &Value::from(r"Payum\Bundle\PayumBundle\Controller\PayumController::getTokenFactory"),
        ])?,
        &Value::from(16384),
    ])?;
    this.call("getPayum", &[])?.call("getTokenFactory", &[])
}
