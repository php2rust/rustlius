//! `PayoutAction`.
//!
//! Upstream: payum/offline/Payum/Offline/Action/PayoutAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\Action\PayoutAction";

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
    let mut model = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&request.call("getModel", &[])?],
    )?;
    if model.item(&Value::from("payout"))?.is_truthy() {
        php::assign(&mut model, &[Some("status".into())], "payedout".into())?;
    } else {
        php::assign(&mut model, &[Some("status".into())], "pending".into())?;
    }
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\Payout")
            && request.call("getModel", &[])?.is_a("ArrayAccess"),
    ))
}
