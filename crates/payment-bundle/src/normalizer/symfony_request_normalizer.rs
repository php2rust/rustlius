//! `SymfonyRequestNormalizer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Normalizer/SymfonyRequestNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Normalizer\SymfonyRequestNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Normalizer\SymfonyRequestNormalizerInterface"])
        .import(&[r"Symfony\Component\HttpFoundation\Request"])
        .method("normalize(Request $request): array", normalize)
        .register();
}

/// `normalize()`.
fn normalize(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        php_array!["http_request" => Value::from(php_array!["uri" => request.call("getUri", &[])?, "method" => request.call("getMethod", &[])?, "query" => request.get("query")?.call("all", &[])?, "request" => request.get("request")?.call("all", &[])?, "headers" => request.get("headers")?.call("all", &[])?, "content" => request.call("getContent", &[])?, "clientIp" => request.call("getClientIp", &[])?])],
    ))
}
