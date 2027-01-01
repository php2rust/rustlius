//! `BcLayerRequestTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/BcLayerRequestTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn bc_layer_request(class: Class) -> Class {
    class.method(
        "getFromRequest(\
                 \\Symfony\\Component\\HttpFoundation\\Request $request, string $key, mixed \
                 $default = null): mixed",
        get_from_request,
    )
}

/// `getFromRequest()`.
fn get_from_request(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let key = &args[1];
    let default = &args[2];
    if request.get("attributes")?.call("has", &[key])?.is_truthy() {
        return request.get("attributes")?.call("get", &[key, default]);
    }
    if request.get("query")?.call("has", &[key])?.is_truthy() {
        return request.get("query")?.call("all", &[])?.item(key);
    }
    if request.get("request")?.call("has", &[key])?.is_truthy() {
        return request.get("request")?.call("all", &[])?.item(key);
    }
    Ok(default.clone())
}
