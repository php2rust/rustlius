//! `PaypalHeaderInjectingClient`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Client/PaypalHeaderInjectingClient.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Client\PaypalHeaderInjectingClient";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\HttpClientInterface"])
        .import(&[
            r"Payum\Core\HttpClientInterface",
            r"Psr\Http\Message\RequestInterface",
            r"Psr\Http\Message\ResponseInterface",
        ])
        .property("private HttpClientInterface $innerClient")
        .method("__construct(HttpClientInterface $innerClient)", constructor)
        .method("send(RequestInterface $request): ResponseInterface", send)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("innerClient", args[0].clone())?;
    Ok(Value::Null)
}

/// `send()`.
fn send(this: &Value, args: &[Value]) -> Outcome {
    let mut request = args[0].clone();
    let host = request.call("getUri", &[])?.call("getHost", &[])?;
    if php::str_contains(&[&host, &Value::from("api-3t.paypal.com")])?.is_truthy() {
        request = request.call(
            "withHeader",
            &[
                &Value::from("PayPal-Partner-Attribution-Id"),
                &Value::from("SYLIUS_MP_PPCP"),
            ],
        )?;
    }
    this.get("innerClient")?.call("send", &[&request])
}
