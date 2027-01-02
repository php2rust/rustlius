//! `HttpPostRedirect`.
//!
//! Upstream: payum/core/Payum/Core/Reply/HttpPostRedirect.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Reply\HttpPostRedirect";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Reply\HttpResponse")
        .property("protected $url")
        .property("protected $fields")
        .method(
            "__construct($url, array $fields = [], $statusCode = 200, array $headers = [])",
            constructor,
        )
        .getter("getUrl()", "url")
        .getter("getFields()", "fields")
        .method(
            "protected prepareContent($url, array $fields)",
            prepare_content,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    let fields = &args[1];
    let status_code = &args[2];
    let headers = &args[3];
    this.set("url", url.clone())?;
    this.set("fields", fields.clone())?;
    this.call_of(
        r"Payum\Core\Reply\HttpResponse",
        "__construct",
        &[
            &this.call("prepareContent", &[url, fields])?,
            status_code,
            headers,
        ],
    )?;
    Ok(Value::Null)
}

/// `prepareContent()`.
fn prepare_content(_: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    let fields = &args[1];
    let mut form_inputs = "".into();
    for (name, value) in fields.pairs()? {
        form_inputs = php::concat(&[
            &form_inputs,
            &php::sprintf(&[
                &Value::from("<input type=\"hidden\" name=\"%1$s\" value=\"%2$s\" />"),
                &php::htmlspecialchars(&[&name, &Value::from(3), &Value::from("UTF-8")])?,
                &php::htmlspecialchars(&[&value, &Value::from(3), &Value::from("UTF-8")])?,
            ])?,
            &Value::from("\n"),
        ])?;
    }
    let content = "<!DOCTYPE html>\n<html>\n    <head>\n        <title>Redirecting...</title>\n  \
                   </head>\n    <body onload=\"document.forms[0].submit();\">\n        <form \
                 action=\"%1$s\" method=\"post\">\n            <p>Redirecting to payment \
                 page...</p>\n            <p>%2$s</p>\n        </form>\n    </body>\n</html>"
        .into();
    php::sprintf(&[
        &content,
        &php::htmlspecialchars(&[url, &Value::from(3), &Value::from("UTF-8")])?,
        &form_inputs,
    ])
}
