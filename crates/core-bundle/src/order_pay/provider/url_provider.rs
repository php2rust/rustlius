//! `UrlProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/UrlProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Provider\UrlProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\OrderPay\Provider\UrlProviderInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Processor\RouteParametersProcessorInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .property("private RouteParametersProcessorInterface $routeParametersProcessor")
        .property("private string $route")
        .property("private array $routeParameters")
        .method(
            "__construct(\
                 RouteParametersProcessorInterface $routeParametersProcessor, string $route, \
                 array $routeParameters)",
            constructor,
        )
        .method(
            "getUrl(PaymentRequestInterface $paymentRequest, int $referenceType = 1): string",
            get_url,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("routeParametersProcessor", args[0].clone())?;
    this.set("route", args[1].clone())?;
    this.set("routeParameters", args[2].clone())?;
    Ok(Value::Null)
}

/// `getUrl()`.
fn get_url(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let reference_type = &args[1];
    let context = Value::from(
        php_array!["paymentRequest" => payment_request.clone(), "payment" => payment_request.call("getPayment", &[])?, "method" => payment_request.call("getMethod", &[])?],
    );
    this.get("routeParametersProcessor")?.call(
        "process",
        &[
            &this.get("route")?,
            &this.get("routeParameters")?,
            reference_type,
            &context,
        ],
    )
}
