//! `RequestTokenVerifier`.
//!
//! Upstream: payum/core/Payum/Core/Security/Util/RequestTokenVerifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Security\Util\RequestTokenVerifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("static isValid($requestUri, $tokenUri)", is_valid)
        .register();
}

/// `isValid()`.
fn is_valid(_: &Value, args: &[Value]) -> Outcome {
    let request_uri = &args[0];
    let token_uri = &args[1];
    let uri = call_static(r"League\Uri\Http", "createFromString", &[request_uri])?;
    let alt_uri = call_static(r"League\Uri\Http", "createFromString", &[token_uri])?;
    let uri_path = call_static(r"League\Uri\Components\Path", "createFromUri", &[&uri])?;
    let alt_uri_path = call_static(r"League\Uri\Components\Path", "createFromUri", &[&alt_uri])?;
    Ok(Value::from(same(
        &php::rawurldecode(&[&php::strval(&uri_path)?])?,
        &php::rawurldecode(&[&php::strval(&alt_uri_path)?])?,
    )))
}
