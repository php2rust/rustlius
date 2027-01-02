//! `StatusAction`.
//!
//! Upstream: payum/offline/Payum/Offline/Action/StatusAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\Action\StatusAction";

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
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    let model = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&request.call("getModel", &[])?],
    )?;
    if loose(&Value::from(false), &model.item(&Value::from("status"))?) {
        request.call("markNew", &[])?;
        return Ok(Value::Null);
    }
    if loose(
        &Value::from("pending"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markPending", &[])?;
        return Ok(Value::Null);
    }
    if loose(
        &Value::from("authorized"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markAuthorized", &[])?;
        return Ok(Value::Null);
    }
    if loose(
        &Value::from("captured"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markCaptured", &[])?;
        return Ok(Value::Null);
    }
    if loose(
        &Value::from("payedout"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markPayedout", &[])?;
        return Ok(Value::Null);
    }
    if loose(
        &Value::from("refunded"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markRefunded", &[])?;
        return Ok(Value::Null);
    }
    if loose(
        &Value::from("canceled"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markCanceled", &[])?;
        return Ok(Value::Null);
    }
    request.call("markUnknown", &[])?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\GetStatusInterface")
            && request.call("getModel", &[])?.is_a("ArrayAccess"),
    ))
}
