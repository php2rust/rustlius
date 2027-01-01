//! `RequestParameterProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Provider/RequestParameterProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Provider\RequestParameterProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Symfony\Component\HttpFoundation\Request"])
        .method(
            "static provide(Request $request, string $key, mixed $default = null): mixed",
            provide,
        )
        .register();
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let key = &args[1];
    let default = &args[2];
    let result = request.get("attributes")?.call("get", &[key, request])?;
    if !same(request, &result) {
        return Ok(result);
    }
    if request.get("query")?.call("has", &[key])?.is_truthy() {
        return request.get("query")?.call("all", &[])?.item(key);
    }
    if request.get("request")?.call("has", &[key])?.is_truthy() {
        return request.get("request")?.call("all", &[])?.item(key);
    }
    Ok(default.clone())
}
