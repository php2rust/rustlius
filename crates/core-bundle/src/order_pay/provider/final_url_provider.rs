//! `FinalUrlProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/FinalUrlProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Provider\FinalUrlProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\OrderPay\Provider\FinalUrlProviderInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Processor\RouteParametersProcessorInterface",
            r"Sylius\Component\Core\Model\PaymentInterface",
        ])
        .property("private RouteParametersProcessorInterface $routeParametersProcessor")
        .property("private string $finalRoute")
        .property("private array $finalRouteParameters")
        .property("private string $retryRoute")
        .property("private array $retryRouteParameters")
        .method(
            "__construct(\
                 RouteParametersProcessorInterface $routeParametersProcessor, string \
                 $finalRoute, array $finalRouteParameters, string $retryRoute, array \
                 $retryRouteParameters)",
            constructor,
        )
        .method(
            "getUrl(?PaymentInterface $payment, int $referenceType = 1): string",
            get_url,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("routeParametersProcessor", args[0].clone())?;
    this.set("finalRoute", args[1].clone())?;
    this.set("finalRouteParameters", args[2].clone())?;
    this.set("retryRoute", args[3].clone())?;
    this.set("retryRouteParameters", args[4].clone())?;
    Ok(Value::Null)
}

/// `getUrl()`.
fn get_url(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let reference_type = &args[1];
    let context = Value::from(
        php_array!["payment" => payment.clone(), "order" => match payment.clone() { Value::Null => Value::Null, object => object.call("getOrder", &[])? }],
    );
    if payment.is_null()
        || same(&payment.call("getState", &[])?, &Value::from("completed"))
        || same(&payment.call("getState", &[])?, &Value::from("authorized"))
    {
        return this.get("routeParametersProcessor")?.call(
            "process",
            &[
                &this.get("finalRoute")?,
                &this.get("finalRouteParameters")?,
                reference_type,
                &context,
            ],
        );
    }
    this.get("routeParametersProcessor")?.call(
        "process",
        &[
            &this.get("retryRoute")?,
            &this.get("retryRouteParameters")?,
            reference_type,
            &context,
        ],
    )
}
