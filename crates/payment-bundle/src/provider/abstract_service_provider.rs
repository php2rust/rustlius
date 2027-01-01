//! `AbstractServiceProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/AbstractServiceProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\AbstractServiceProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[
            r"Sylius\Bundle\PaymentBundle\Provider\ServiceProviderAwareProviderInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\HttpResponseProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Contracts\Service\ServiceProviderInterface",
        ])
        .property("protected ServiceProviderInterface $locator")
        .method(
            "supports(Request $request, PaymentRequestInterface $paymentRequest): bool",
            supports,
        )
        .method(
            "getResponse(Request $request, PaymentRequestInterface $paymentRequest): Response",
            get_response,
        )
        .method("getProviderIndexes(): array", get_provider_indexes)
        .method(
            "getHttpResponseProvider(string $index): ?HttpResponseProviderInterface",
            get_http_response_provider,
        )
        .method(
            "protected getHttpResponseProviderIndex(\
                 PaymentRequestInterface $paymentRequest): string",
            |_, _| {
                Err(php::abstract_method(
                    r"Sylius\Bundle\PaymentBundle\Provider\AbstractServiceProvider",
                    "getHttpResponseProviderIndex",
                ))
            },
        )
        .register();
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let payment_request = &args[1];
    let index = this.call("getHttpResponseProviderIndex", &[payment_request])?;
    let http_response_provider = this.call("getHttpResponseProvider", &[&index])?;
    if http_response_provider.is_null() {
        return Ok(Value::from(false));
    }
    http_response_provider.call("supports", &[request, payment_request])
}

/// `getResponse()`.
fn get_response(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let payment_request = &args[1];
    let index = this.call("getHttpResponseProviderIndex", &[payment_request])?;
    let http_response_provider = this.call("getHttpResponseProvider", &[&index])?;
    if http_response_provider.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\PaymentBundle\Exception\PaymentRequestNotSupportedException",
            &[&php::sprintf(&[
                &Value::from(
                    "No PaymentRequest HTTP Response provider supported for \"%s\" (providers \
                 available are: %s).",
                ),
                &index,
                &php::implode(&[&Value::from(", "), &this.call("getProviderIndexes", &[])?])?,
            ])?],
        )?);
    }
    http_response_provider.call("getResponse", &[request, payment_request])
}

/// `getProviderIndexes()`.
fn get_provider_indexes(this: &Value, _: &[Value]) -> Outcome {
    php::array_keys(&[&this.get("locator")?.call("getProvidedServices", &[])?])
}

/// `getHttpResponseProvider()`.
fn get_http_response_provider(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    if same(
        &Value::from(false),
        &this.get("locator")?.call("has", &[index])?,
    ) {
        return Ok(Value::Null);
    }
    this.get("locator")?.call("get", &[index])
}
