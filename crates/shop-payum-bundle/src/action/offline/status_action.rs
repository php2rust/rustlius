//! `StatusAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/Offline/StatusAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Action\Offline\StatusAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .method("execute($request): void", execute)
        .method("supports($request): bool", supports)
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
    if same(&Value::from(false), &model.item(&Value::from("status"))?) {
        request.call("markNew", &[])?;
        return Ok(Value::Null);
    }
    if same(
        &Value::from("pending"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markNew", &[])?;
        return Ok(Value::Null);
    }
    if same(
        &Value::from("authorized"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markAuthorized", &[])?;
        return Ok(Value::Null);
    }
    if same(
        &Value::from("captured"),
        &model.item(&Value::from("status"))?,
    ) {
        request.call("markCaptured", &[])?;
        return Ok(Value::Null);
    }
    if same(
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
