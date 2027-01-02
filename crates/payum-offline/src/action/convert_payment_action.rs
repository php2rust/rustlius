//! `ConvertPaymentAction`.
//!
//! Upstream: payum/offline/Payum/Offline/Action/ConvertPaymentAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\Action\ConvertPaymentAction";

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
    let payment = request.call("getSource", &[])?;
    let mut details = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&payment.call("getDetails", &[])?],
    )?;
    php::assign(
        &mut details,
        &[Some("amount".into())],
        payment.call("getTotalAmount", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("currency".into())],
        payment.call("getCurrencyCode", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("number".into())],
        payment.call("getNumber", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("description".into())],
        payment.call("getDescription", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("client_email".into())],
        payment.call("getClientEmail", &[])?,
    )?;
    php::assign(
        &mut details,
        &[Some("client_id".into())],
        payment.call("getClientId", &[])?,
    )?;
    details.call("defaults", &[&Value::from(php_array!["paid" => true])])?;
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
                .is_a(r"Payum\Core\Model\PaymentInterface")
            && loose(&request.call("getTo", &[])?, &Value::from("array")),
    ))
}
