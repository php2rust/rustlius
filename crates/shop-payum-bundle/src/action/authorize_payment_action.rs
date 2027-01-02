//! `AuthorizePaymentAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/AuthorizePaymentAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Action\AuthorizePaymentAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Action\GatewayAwareAction")
        .import(&[r"Sylius\Bundle\PayumBundle\Provider\PaymentDescriptionProviderInterface"])
        .property("private PaymentDescriptionProviderInterface $paymentDescriptionProvider")
        .method(
            "__construct(PaymentDescriptionProviderInterface $paymentDescriptionProvider)",
            constructor,
        )
        .method("execute($request): void", execute)
        .method("supports($request): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentDescriptionProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let status;
    let mut convert = Value::Null;
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    let payment = request.call("getModel", &[])?;
    let order = payment.call("getOrder", &[])?;
    this.get("gateway")?.call(
        "execute",
        &[&{
            status = construct(r"Sylius\Bundle\PayumBundle\Request\GetStatus", &[&payment])?;
            status.clone()
        }],
    )?;
    if status.call("isNew", &[])?.is_truthy() {
        match php::attempt(|| {
            this.get("gateway")?.call(
                "execute",
                &[&{
                    convert = construct(
                        r"Payum\Core\Request\Convert",
                        &[
                            &payment,
                            &Value::from("array"),
                            &request.call("getToken", &[])?,
                        ],
                    )?;
                    convert.clone()
                }],
            )?;
            payment.call("setDetails", &[&convert.call("getResult", &[])?])?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Payum\Core\Exception\RequestNotSupportedException"],
                ) =>
            {
                let payum_payment = construct(r"Payum\Core\Model\Payment", &[])?;
                payum_payment.call("setNumber", &[&order.call("getNumber", &[])?])?;
                payum_payment.call("setTotalAmount", &[&payment.call("getAmount", &[])?])?;
                payum_payment.call("setCurrencyCode", &[&order.call("getCurrencyCode", &[])?])?;
                payum_payment.call(
                    "setClientEmail",
                    &[&order.call("getCustomer", &[])?.call("getEmail", &[])?],
                )?;
                payum_payment.call(
                    "setClientId",
                    &[&order.call("getCustomer", &[])?.call("getId", &[])?],
                )?;
                payum_payment.call(
                    "setDescription",
                    &[&this
                        .get("paymentDescriptionProvider")?
                        .call("getPaymentDescription", &[&payment])?],
                )?;
                payum_payment.call("setDetails", &[&payment.call("getDetails", &[])?])?;
                this.get("gateway")?.call(
                    "execute",
                    &[&{
                        convert = construct(
                            r"Payum\Core\Request\Convert",
                            &[
                                &payum_payment,
                                &Value::from("array"),
                                &request.call("getToken", &[])?,
                            ],
                        )?;
                        convert.clone()
                    }],
                )?;
                payment.call("setDetails", &[&convert.call("getResult", &[])?])?;
            }
            Err(thrown) => return Err(thrown),
        }
    }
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
        request.is_a(r"Payum\Core\Request\Authorize")
            && request
                .call("getModel", &[])?
                .is_a(r"Sylius\Component\Core\Model\PaymentInterface"),
    ))
}
