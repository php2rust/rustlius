//! `ExecuteSameRequestWithPaymentDetailsAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/ExecuteSameRequestWithPaymentDetailsAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\Action\ExecuteSameRequestWithPaymentDetailsAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Action\GatewayAwareAction")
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
    let payment = request.call("getModel", &[])?;
    let details = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&payment.call("getDetails", &[])?],
    )?;
    let outcome = php::attempt(|| {
        request.call("setModel", &[&details])?;
        this.get("gateway")?.call("execute", &[request])?;
        Ok(())
    });
    payment.call("setDetails", &[&php::to_array(&details)?])?;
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
        request.is_a(r"Payum\Core\Request\Generic")
            && request
                .call("getModel", &[])?
                .is_a(r"Sylius\Component\Payment\Model\PaymentInterface"),
    ))
}
