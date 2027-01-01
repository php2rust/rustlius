//! `GatewayFactoryHttpResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/GatewayFactoryHttpResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\GatewayFactoryHttpResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\PaymentBundle\Provider\AbstractServiceProvider")
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Contracts\Service\ServiceProviderInterface",
        ])
        .property("private GatewayFactoryNameProviderInterface $gatewayFactoryNameProvider")
        .property("protected ServiceProviderInterface $locator")
        .method(
            "__construct(\
                 GatewayFactoryNameProviderInterface $gatewayFactoryNameProvider, \
                 ServiceProviderInterface $locator)",
            constructor,
        )
        .method(
            "protected getHttpResponseProviderIndex(\
                 PaymentRequestInterface $paymentRequest): string",
            get_http_response_provider_index,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("gatewayFactoryNameProvider", args[0].clone())?;
    this.set("locator", args[1].clone())?;
    Ok(Value::Null)
}

/// `getHttpResponseProviderIndex()`.
fn get_http_response_provider_index(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    this.get("gatewayFactoryNameProvider")?
        .call("provideFromPaymentRequest", &[payment_request])
}
