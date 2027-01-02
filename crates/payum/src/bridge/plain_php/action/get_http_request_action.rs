//! `GetHttpRequestAction`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/PlainPhp/Action/GetHttpRequestAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\PlainPhp\Action\GetHttpRequestAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .method("execute($request)", execute)
        .method("supports($request)", supports)
        .register();
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    // A Rust server has no superglobals: they are empty, as on the command line.
    let [server, get, post] = [(); 3].map(|()| Value::from(PhpArray::new()));
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    request.set(
        "method",
        match server.item(&Value::from("REQUEST_METHOD"))? {
            Value::Null => "GET".into(),
            value => value,
        },
    )?;
    request.set("query", get)?;
    request.set("request", post)?;
    request.set(
        "clientIp",
        match server.item(&Value::from("REMOTE_ADDR"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    request.set(
        "uri",
        match server.item(&Value::from("REQUEST_URI"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    request.set(
        "userAgent",
        match server.item(&Value::from("HTTP_USER_AGENT"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    request.set(
        "content",
        php::file_get_contents(&[&Value::from("php://input")])?,
    )?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\GetHttpRequest"),
    ))
}
