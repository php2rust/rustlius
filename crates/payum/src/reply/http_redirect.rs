//! `HttpRedirect`.
//!
//! Upstream: payum/core/Payum/Core/Reply/HttpRedirect.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Reply\HttpRedirect";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Reply\HttpResponse")
        .property("protected $url")
        .method(
            "__construct($url, $statusCode = 302, array $headers = [])",
            constructor,
        )
        .getter("getUrl()", "url")
        .method("protected prepareContent($url)", prepare_content)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    let status_code = &args[1];
    let mut headers = args[2].clone();
    this.set("url", url.clone())?;
    php::assign(&mut headers, &[Some("Location".into())], url.clone())?;
    this.call_of(
        r"Payum\Core\Reply\HttpResponse",
        "__construct",
        &[&this.call("prepareContent", &[url])?, status_code, &headers],
    )?;
    Ok(Value::Null)
}

/// `prepareContent()`.
fn prepare_content(_: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    if !url.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Cannot redirect to an empty URL.")],
        )?);
    }
    php::sprintf(&[
        &Value::from(
            "<!DOCTYPE html>\n<html>\n    <head>\n        <meta charset=\"UTF-8\" />\n     \
                    <meta http-equiv=\"refresh\" content=\"1;url=%1$s\" />\n\n        \
                 <title>Redirecting to %1$s</title>\n    </head>\n    <body>\n        \
                 Redirecting to %1$s.\n    </body>\n</html>",
        ),
        &php::htmlspecialchars(&[url, &Value::from(3), &Value::from("UTF-8")])?,
    ])
}
