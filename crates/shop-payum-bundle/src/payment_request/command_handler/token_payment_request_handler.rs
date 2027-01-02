//! `TokenPaymentRequestHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandHandler/TokenPaymentRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\CommandHandler\TokenPaymentRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\PaymentBundle\Command\PaymentRequestHashAwareInterface", r"Sylius\Bundle\PaymentBundle\Provider\PaymentRequestProviderInterface", r"Sylius\Bundle\PayumBundle\Factory\TokenAggregateRequestFactoryInterface", r"Sylius\Bundle\PayumBundle\PaymentRequest\Factory\PayumTokenFactoryInterface", r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\AfterTokenRequestProcessorInterface", r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\RequestProcessorInterface", r"Sylius\Bundle\PayumBundle\PaymentRequest\Resolver\DoctrineProxyObjectResolverInterface"])
.property("private PaymentRequestProviderInterface $paymentRequestProvider")
.property("private DoctrineProxyObjectResolverInterface $doctrineProxyObjectResolver")
.property("private PayumTokenFactoryInterface $payumTokenFactory")
.property("private RequestProcessorInterface $requestProcessor")
.property("private AfterTokenRequestProcessorInterface $afterTokenRequestProcessor")
.property("private TokenAggregateRequestFactoryInterface $payumRequestFactory")
.method("__construct(\
                 PaymentRequestProviderInterface $paymentRequestProvider, \
                 DoctrineProxyObjectResolverInterface $doctrineProxyObjectResolver, \
                 PayumTokenFactoryInterface $payumTokenFactory, RequestProcessorInterface \
                 $requestProcessor, AfterTokenRequestProcessorInterface \
                 $afterTokenRequestProcessor, TokenAggregateRequestFactoryInterface \
                 $payumRequestFactory)", constructor)
.method("__invoke(PaymentRequestHashAwareInterface $command): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestProvider", args[0].clone())?;
    this.set("doctrineProxyObjectResolver", args[1].clone())?;
    this.set("payumTokenFactory", args[2].clone())?;
    this.set("requestProcessor", args[3].clone())?;
    this.set("afterTokenRequestProcessor", args[4].clone())?;
    this.set("payumRequestFactory", args[5].clone())?;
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
    let mut token = this
        .get("payumTokenFactory")?
        .call("createNew", &[&payment_request])?;
    let request = this
        .get("payumRequestFactory")?
        .call("createNewWithToken", &[&token])?;
    token = request.call("getToken", &[])?;
    if token.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\PayumBundle\Exception\NonExistingPayumTokenException",
            &[],
        )?);
    }
    this.get("requestProcessor")?.call(
        "process",
        &[
            &payment_request,
            &request,
            &token.call("getGatewayName", &[])?,
        ],
    )?;
    this.get("afterTokenRequestProcessor")?
        .call("process", &[&payment_request, &token])?;
    Ok(Value::Null)
}
