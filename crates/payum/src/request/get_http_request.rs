//! `GetHttpRequest`.
//!
//! Upstream: payum/core/Payum/Core/Request/GetHttpRequest.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\GetHttpRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("$query")
        .property("$request")
        .property("$method")
        .property("$uri")
        .property("$clientIp")
        .property("$userAgent")
        .property("$content")
        // PHP adds it to the object when the request comes from Symfony.
        .property("$headers")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("query", Value::from(PhpArray::new()))?;
    this.set("request", Value::from(PhpArray::new()))?;
    this.set("method", Value::from(""))?;
    this.set("uri", Value::from(""))?;
    this.set("clientIp", Value::from(""))?;
    this.set("userAgent", Value::from(""))?;
    this.set("content", Value::from(""))?;
    Ok(Value::Null)
}
