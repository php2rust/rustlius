//! `RequestOption`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Context/Option/RequestOption.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Context\Option\RequestOption";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Symfony\Component\HttpFoundation\Request"])
        .property("private Request $request")
        .method("__construct(Request $request)", constructor)
        .getter("request(): Request", "request")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("request", args[0].clone())?;
    Ok(Value::Null)
}
