//! `HttpResponse`.
//!
//! Upstream: payum/core/Payum/Core/Reply/HttpResponse.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Reply\HttpResponse";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Reply\Base")
        .property("protected $content")
        .property("protected $statusCode")
        .property("protected $headers")
        .method(
            "__construct($content, $statusCode = 200, array $headers = [])",
            constructor,
        )
        .getter("getContent()", "content")
        .getter("getStatusCode()", "statusCode")
        .getter("getHeaders()", "headers")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let content = &args[0];
    let status_code = &args[1];
    let headers = &args[2];
    this.set("content", content.clone())?;
    this.set("statusCode", status_code.clone())?;
    this.set("headers", headers.clone())?;
    Ok(Value::Null)
}
