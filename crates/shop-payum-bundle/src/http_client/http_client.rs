//! `HttpClient`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/HttpClient/HttpClient.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\HttpClient\HttpClient";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\HttpClientInterface"])
        .import(&[
            r"Psr\Http\Client\ClientInterface",
            r"Psr\Http\Message\RequestInterface",
        ])
        .property("private ClientInterface $client")
        .method("__construct(ClientInterface $client)", constructor)
        .method("send(RequestInterface $request)", send)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("client", args[0].clone())?;
    Ok(Value::Null)
}

/// `send()`.
fn send(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    this.get("client")?.call("sendRequest", &[request])
}
