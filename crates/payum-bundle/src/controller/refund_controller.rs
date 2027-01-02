//! `RefundController`.
//!
//! Upstream: payum/payum-bundle/Controller/RefundController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Controller\RefundController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Bundle\PayumBundle\Controller\PayumController")
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method("doAction(Request $request): Response", do_action)
        .register();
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
        &[&construct(r"Payum\Core\Request\Refund", &[&token])?],
    )?;
    this.call("getPayum", &[])?
        .call("getHttpRequestVerifier", &[])?
        .call("invalidate", &[&token])?;
    Ok(if token.call("getAfterUrl", &[])?.is_truthy() {
        this.call("redirect", &[&token.call("getAfterUrl", &[])?])?
    } else {
        construct(
            r"Symfony\Component\HttpFoundation\Response",
            &[&Value::from(""), &Value::from(204)],
        )?
    })
}
