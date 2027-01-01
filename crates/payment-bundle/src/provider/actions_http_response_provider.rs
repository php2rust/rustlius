//! `ActionsHttpResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/ActionsHttpResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\ActionsHttpResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\PaymentBundle\Provider\AbstractServiceProvider")
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Contracts\Service\ServiceProviderInterface",
        ])
        .property("protected ServiceProviderInterface $locator")
        .method(
            "__construct(ServiceProviderInterface $locator)",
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
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `getHttpResponseProviderIndex()`.
fn get_http_response_provider_index(_: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    payment_request.call("getAction", &[])
}
