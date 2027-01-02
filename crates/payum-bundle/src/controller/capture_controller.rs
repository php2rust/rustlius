//! `CaptureController`.
//!
//! Upstream: payum/payum-bundle/Controller/CaptureController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Controller\CaptureController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Bundle\PayumBundle\Controller\PayumController")
        .import(&[
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .method(
            "doSessionTokenAction(Request $request): RedirectResponse",
            do_session_token_action,
        )
        .method("doAction(Request $request): RedirectResponse", do_action)
        .register();
}

/// `doSessionTokenAction()`.
fn do_session_token_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    if same(&Value::from(false), &request.call("hasSession", &[])?) {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &Value::from(400),
                &Value::from("This controller requires session to be started."),
            ],
        )?);
    }
    let hash = request
        .call("getSession", &[])?
        .call("get", &[&Value::from("payum_token")])?;
    if hash.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &Value::from(400),
                &Value::from("This controller requires token hash to be stored in the session."),
            ],
        )?);
    }
    request
        .call("getSession", &[])?
        .call("remove", &[&Value::from("payum_token")])?;
    let redirect_url = this.call(
        "generateUrl",
        &[
            &Value::from("payum_capture_do"),
            &php::array_replace(&[
                &request.get("query")?.call("all", &[])?,
                &Value::from(php_array!["payum_token" => hash.clone()]),
            ])?,
        ],
    )?;
    if request
        .call("isMethod", &[&Value::from("POST")])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Payum\Core\Reply\HttpPostRedirect",
            &[&redirect_url, &request.get("request")?.call("all", &[])?],
        )?);
    }
    this.call("redirect", &[&redirect_url])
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
        &[&construct(r"Payum\Core\Request\Capture", &[&token])?],
    )?;
    this.call("getPayum", &[])?
        .call("getHttpRequestVerifier", &[])?
        .call("invalidate", &[&token])?;
    this.call("redirect", &[&token.call("getAfterUrl", &[])?])
}
