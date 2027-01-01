//! `GatewayFactoryNameProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/GatewayFactoryNameProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\GatewayFactoryNameProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\GatewayFactoryNameProviderInterface"])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .method(
            "provide(PaymentMethodInterface $paymentMethod): string",
            provide,
        )
        .method(
            "provideFromPaymentRequest(PaymentRequestInterface $paymentRequest): string",
            provide_from_payment_request,
        )
        .register();
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let payment_method = &args[0];
    let gateway_config = payment_method.call("getGatewayConfig", &[])?;
    Ok(
        match gateway_config
            .call("getConfig", &[])?
            .item(&Value::from("factory"))?
        {
            Value::Null => gateway_config.call("getFactoryName", &[])?,
            value => value,
        },
    )
}

/// `provideFromPaymentRequest()`.
fn provide_from_payment_request(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let payment_method = payment_request.call("getMethod", &[])?;
    this.call("provide", &[&payment_method])
}
