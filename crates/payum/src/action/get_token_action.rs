//! `GetTokenAction`.
//!
//! Upstream: payum/core/Payum/Core/Action/GetTokenAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Action\GetTokenAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[r"Payum\Core\Storage\StorageInterface"])
        .property("private $tokenStorage")
        .setter(
            "__construct(StorageInterface $tokenStorage)",
            "tokenStorage",
        )
        .method("execute($request)", execute)
        .method("supports($request)", supports)
        .register();
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    let token = this
        .get("tokenStorage")?
        .call("find", &[&request.call("getHash", &[])?])?;
    if loose(&Value::from(false), &token) {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from("The token %s could not be found"),
                &request.call("getHash", &[])?,
            ])?],
        )?);
    }
    request.call("setToken", &[&token])?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(request.is_a(r"Payum\Core\Request\GetToken")))
}
