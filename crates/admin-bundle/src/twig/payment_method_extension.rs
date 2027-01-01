//! `PaymentMethodExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/PaymentMethodExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\PaymentMethodExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .property("private readonly array $gatewayFactories")
        .property("private readonly array $excludedGatewayFactories")
        .method(
            "__construct(array $gatewayFactories, array $excludedGatewayFactories = [])",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method("getPaymentGateways(): array", get_payment_gateways)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("gatewayFactories", args[0].clone())?;
    this.set("excludedGatewayFactories", args[1].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_admin_get_payment_gateways"),
            &Value::from(php_array![this.clone(), "getPaymentGateways"])
        ]
    )?]))
}

/// `getPaymentGateways()`.
fn get_payment_gateways(this: &Value, _: &[Value]) -> Outcome {
    php::array_filter(&[
        &this.get("gatewayFactories")?,
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let gateway_factory = &args[0];
                Ok(Value::from(
                    !php::in_array(&[
                        gateway_factory,
                        &this.get("excludedGatewayFactories")?,
                        &Value::from(true),
                    ])?
                    .is_truthy(),
                ))
            })
        },
        &Value::from(2),
    ])
}
