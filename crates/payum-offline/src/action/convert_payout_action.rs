//! `ConvertPayoutAction`.
//!
//! Upstream: payum/offline/Payum/Offline/Action/ConvertPayoutAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\Action\ConvertPayoutAction";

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
    let payout = request.call("getSource", &[])?;
    let mut details = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&payout.call("getDetails", &[])?],
    )?;
    php::assign(
        &mut details,
        &[Some("amount".into())],
        payout.call("getTotalAmount", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("currency".into())],
        payout.call("getCurrencyCode", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("description".into())],
        payout.call("getDescription", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("recipient_email".into())],
        payout.call("getRecipientEmail", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("recipient_id".into())],
        payout.call("getRecipientId", &[])?,
    )?;
    details.call("defaults", &[&Value::from(php_array!["payout" => true])])?;
    request.call("setResult", &[&php::to_array(&details)?])?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\Convert")
            && request
                .call("getSource", &[])?
                .is_a(r"Payum\Core\Model\PayoutInterface")
            && loose(&request.call("getTo", &[])?, &Value::from("array")),
    ))
}
