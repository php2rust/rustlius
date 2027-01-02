//! `ExecuteSameRequestWithModelDetailsAction`.
//!
//! Upstream: payum/core/Payum/Core/Action/ExecuteSameRequestWithModelDetailsAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Action\ExecuteSameRequestWithModelDetailsAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Action\ActionInterface",
            r"Payum\Core\GatewayAwareInterface",
        ])
        .uses(crate::gateway_aware::gateway_aware)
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
    let model = request.call("getModel", &[])?;
    let mut details = model.call("getDetails", &[])?;
    if php::is_array(&[&details])?.is_truthy() {
        details = call_static(
            r"Payum\Core\Bridge\Spl\ArrayObject",
            "ensureArrayObject",
            &[&details],
        )?;
    }
    request.call("setModel", &[&details])?;
    let outcome = php::attempt(|| {
        this.get("gateway")?.call("execute", &[request])?;
        Ok(())
    });
    if model.is_a(r"Payum\Core\Model\DetailsAwareInterface") {
        model.call("setDetails", &[&details])?;
    }
    match outcome {
        Ok(()) => {}
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Model\ModelAggregateInterface")
            && request.is_a(r"Payum\Core\Model\ModelAwareInterface")
            && request
                .call("getModel", &[])?
                .is_a(r"Payum\Core\Model\DetailsAggregateInterface"),
    ))
}
