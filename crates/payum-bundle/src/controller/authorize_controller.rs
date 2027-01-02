//! `AuthorizeController`.
//!
//! Upstream: payum/payum-bundle/Controller/AuthorizeController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Controller\AuthorizeController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Bundle\PayumBundle\Controller\PayumController")
        .import(&[
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .method("doAction(Request $request): RedirectResponse", do_action)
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
        &[&construct(r"Payum\Core\Request\Authorize", &[&token])?],
    )?;
    this.call("getPayum", &[])?
        .call("getHttpRequestVerifier", &[])?
        .call("invalidate", &[&token])?;
    this.call("redirect", &[&token.call("getAfterUrl", &[])?])
}
