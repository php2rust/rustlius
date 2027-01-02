//! `ConvertPaymentAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/Offline/ConvertPaymentAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Action\Offline\ConvertPaymentAction";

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
    request.call("setResult", &[&Value::from(php_array!["paid" => false])])?;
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
            && same(&request.call("getTo", &[])?, &Value::from("array")),
    ))
}
