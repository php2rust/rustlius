//! `RequestProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Processor/RequestProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\RequestProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\RequestProcessorInterface",
        ])
        .import(&[
            r"Payum\Core\Payum",
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\PayumBundle\PaymentRequest\Context\PaymentRequestContextInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .property("private Payum $payum")
        .property("private PaymentRequestContextInterface $payumApiContext")
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(\
                 Payum $payum, PaymentRequestContextInterface $payumApiContext, \
                 StateMachineInterface $stateMachine)",
            constructor,
        )
        .method(
            "process(\
                 PaymentRequestInterface $paymentRequest, mixed $request, string $gatewayName): \
                 void",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payum", args[0].clone())?;
    this.set("payumApiContext", args[1].clone())?;
    this.set("stateMachine", args[2].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let request = &args[1];
    let gateway_name = &args[2];
    let gateway = this.get("payum")?.call("getGateway", &[gateway_name])?;
    this.get("payumApiContext")?
        .call("enable", &[payment_request])?;
    let reply = gateway.call("execute", &[request, &Value::from(true)])?;
    this.get("payumApiContext")?.call("disable", &[])?;
    if !reply.is_null() {
        return Ok(Value::Null);
    }
    this.get("stateMachine")?.call(
        "apply",
        &[
            payment_request,
            &Value::from("sylius_payment_request"),
            &Value::from("complete"),
        ],
    )?;
    if false == request.is_a(r"Payum\Core\Security\TokenAggregateInterface") {
        return Ok(Value::Null);
    }
    let token = request.call("getToken", &[])?;
    if token.is_null() {
        return Ok(Value::Null);
    }
    this.get("payum")?
        .call("getHttpRequestVerifier", &[])?
        .call("invalidate", &[&token])?;
    Ok(Value::Null)
}
