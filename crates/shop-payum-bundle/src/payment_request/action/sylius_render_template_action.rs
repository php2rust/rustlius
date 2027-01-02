//! `SyliusRenderTemplateAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Action/SyliusRenderTemplateAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\Action\SyliusRenderTemplateAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[
            r"Sylius\Bundle\PayumBundle\PaymentRequest\Context\PaymentRequestContextInterface",
        ])
        .property("private PaymentRequestContextInterface $payumApiContext")
        .method(
            "__construct(PaymentRequestContextInterface $payumApiContext)",
            constructor,
        )
        .method("execute($request): void", execute)
        .method("supports($request): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payumApiContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    let payment_request = this
        .get("payumApiContext")?
        .call("getPaymentRequest", &[])?;
    let details = payment_request.call("getResponseData", &[])?;
    payment_request.call(
        "setResponseData",
        &[&php::array_merge(&[
            &details,
            &request.call("getParameters", &[])?,
        ])?],
    )?;
    request.call("setResult", &[&Value::from("")])?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        this.get("payumApiContext")?
            .call("isEnabled", &[])?
            .is_truthy()
            && request.is_a(r"Payum\Core\Request\RenderTemplate"),
    ))
}
