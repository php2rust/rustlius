//! `HttplugClient`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Httplug/HttplugClient.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Httplug\HttplugClient";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\HttpClientInterface"])
        .import(&[
            r"Http\Client\HttpClient",
            r"Psr\Http\Message\RequestInterface",
        ])
        .property("private $client")
        .setter("__construct(HttpClient $client)", "client")
        .method("send(RequestInterface $request)", send)
        .register();
}

/// `send()`.
fn send(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    this.get("client")?.call("sendRequest", &[request])
}
