//! `PayoutPayoutAction`.
//!
//! Upstream: payum/core/Payum/Core/Action/PayoutPayoutAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Action\PayoutPayoutAction";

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
    let status;
    let convert;
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    let payout = request.call("getModel", &[])?;
    this.get("gateway")?.call(
        "execute",
        &[&{
            status = construct(r"Payum\Core\Request\GetHumanStatus", &[&payout])?;
            status.clone()
        }],
    )?;
    if status.call("isNew", &[])?.is_truthy() {
        this.get("gateway")?.call(
            "execute",
            &[&{
                convert = construct(
                    r"Payum\Core\Request\Convert",
                    &[
                        &payout,
                        &Value::from("array"),
                        &request.call("getToken", &[])?,
                    ],
                )?;
                convert.clone()
            }],
        )?;
        payout.call("setDetails", &[&convert.call("getResult", &[])?])?;
    }
    let details = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&payout.call("getDetails", &[])?],
    )?;
    request.call("setModel", &[&details])?;
    let outcome = php::attempt(|| {
        this.get("gateway")?.call("execute", &[request])?;
        Ok(())
    });
    payout.call("setDetails", &[&details])?;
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
        request.is_a(r"Payum\Core\Request\Payout")
            && request
                .call("getModel", &[])?
                .is_a(r"Payum\Core\Model\PayoutInterface"),
    ))
}
