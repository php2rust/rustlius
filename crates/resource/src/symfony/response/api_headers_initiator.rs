//! `ApiHeadersInitiator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Response/ApiHeadersInitiator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Response\ApiHeadersInitiator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\Response\HeadersInitiatorInterface"])
        .method(
            "initializeHeaders(string $mimeType): array",
            initialize_headers,
        )
        .register();
}

/// `initializeHeaders()`.
fn initialize_headers(_: &Value, args: &[Value]) -> Outcome {
    let mime_type = &args[0];
    Ok(Value::from(
        php_array!["Content-Type" => php::sprintf(&[&Value::from("%s; charset=utf-8"), mime_type])?, "Vary" => "Accept", "X-Content-Type-Options" => "nosniff", "X-Frame-Options" => "deny"],
    ))
}
