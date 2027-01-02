//! `HttplugClient`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Httplug/HttplugClient.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Httplug\HttplugClient";

/// Registers the class. PHP wants a `Http\Client\HttpClient`, a deprecated name of
/// `ClientInterface` that Symfony's client does not have.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\HttpClientInterface"])
        .import(&[
            r"Psr\Http\Client\ClientInterface",
            r"Psr\Http\Message\RequestInterface",
        ])
        .property("private $client")
        .setter("__construct(ClientInterface $client)", "client")
        .method("send(RequestInterface $request)", send)
        .register();
}

/// `send()`.
fn send(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    this.get("client")?.call("sendRequest", &[request])
}
