//! `ModelPaymentRequestHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandHandler/ModelPaymentRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\CommandHandler\ModelPaymentRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\PaymentBundle\Command\PaymentRequestHashAwareInterface", r"Sylius\Bundle\PaymentBundle\Provider\PaymentRequestProviderInterface", r"Sylius\Bundle\PayumBundle\Factory\GetStatusFactoryInterface", r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\RequestProcessorInterface", r"Sylius\Bundle\PayumBundle\PaymentRequest\Resolver\DoctrineProxyObjectResolverInterface"])
.property("private PaymentRequestProviderInterface $paymentRequestProvider")
.property("private DoctrineProxyObjectResolverInterface $doctrineProxyObjectResolver")
.property("private RequestProcessorInterface $requestProcessor")
.property("private GetStatusFactoryInterface $factory")
.method("__construct(\
                 PaymentRequestProviderInterface $paymentRequestProvider, \
                 DoctrineProxyObjectResolverInterface $doctrineProxyObjectResolver, \
                 RequestProcessorInterface $requestProcessor, GetStatusFactoryInterface \
                 $factory)", constructor)
.method("__invoke(PaymentRequestHashAwareInterface $command): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestProvider", args[0].clone())?;
    this.set("doctrineProxyObjectResolver", args[1].clone())?;
    this.set("requestProcessor", args[2].clone())?;
    this.set("factory", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let payment_request = this
        .get("paymentRequestProvider")?
        .call("provide", &[command])?;
    this.get("doctrineProxyObjectResolver")?
        .call("resolve", &[&payment_request])?;
    let payment = payment_request.call("getPayment", &[])?;
    let request = this
        .get("factory")?
        .call("createNewWithModel", &[&payment])?;
    let payment_method = payment_request.call("getMethod", &[])?;
    let gateway_config = payment_method.call("getGatewayConfig", &[])?;
    this.get("requestProcessor")?.call(
        "process",
        &[
            &payment_request,
            &request,
            &gateway_config.call("getGatewayName", &[])?,
        ],
    )?;
    Ok(Value::Null)
}
