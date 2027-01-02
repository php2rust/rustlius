//! `NotifyController`.
//!
//! Upstream: payum/payum-bundle/Controller/NotifyController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Controller\NotifyController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Bundle\PayumBundle\Controller\PayumController")
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "doUnsafeAction(Request $request): Response",
            do_unsafe_action,
        )
        .method("doAction(Request $request): Response", do_action)
        .register();
}

/// `doUnsafeAction()`.
fn do_unsafe_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let gateway = this.call("getPayum", &[])?.call(
        "getGateway",
        &[&request
            .get("attributes")?
            .call("get", &[&Value::from("gateway")])?],
    )?;
    gateway.call(
        "execute",
        &[&construct(r"Payum\Core\Request\Notify", &[&Value::Null])?],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&Value::from(""), &Value::from(204)],
    )
}

/// `doAction()`.
fn do_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = this
        .call("getPayum", &[])?
        .call("getHttpRequestVerifier", &[])?
        .call("verify", &[request])?;
    let gateway = this
        .call("getPayum", &[])?
        .call("getGateway", &[&token.call("getGatewayName", &[])?])?;
    gateway.call(
        "execute",
        &[&construct(r"Payum\Core\Request\Notify", &[&token])?],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&Value::from(""), &Value::from(204)],
    )
}
