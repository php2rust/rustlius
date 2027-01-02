//! `HttpRequestVerifierBuilder`.
//!
//! Upstream: payum/payum-bundle/Builder/HttpRequestVerifierBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Builder\HttpRequestVerifierBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Payum\Core\Security\HttpRequestVerifierInterface",
            r"Payum\Core\Storage\StorageInterface",
        ])
        .method(
            "__invoke(...$arguments): HttpRequestVerifierInterface",
            invoke,
        )
        .method(
            "build(StorageInterface $tokenStorage): HttpRequestVerifierInterface",
            build,
        )
        .register();
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    this.call("build", &args.iter().collect::<Vec<_>>())
}

/// `build()`.
fn build(_: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    construct(
        r"Payum\Bundle\PayumBundle\Security\HttpRequestVerifier",
        &[token_storage],
    )
}
