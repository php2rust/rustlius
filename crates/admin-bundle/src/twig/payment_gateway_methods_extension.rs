//! `PaymentGatewayMethodsExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/PaymentGatewayMethodsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\PaymentGatewayMethodsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Twig\Extension\AbstractExtension")
.import(&[r"Sylius\Bundle\AdminBundle\Provider\PaymentGatewayMethodsProviderInterface"])
.property("private readonly PaymentGatewayMethodsProviderInterface $paymentGatewayMethodsProvider")
.method("__construct(PaymentGatewayMethodsProviderInterface $paymentGatewayMethodsProvider)", constructor)
.method("getFunctions(): array", get_functions)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentGatewayMethodsProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_payment_gateway_methods"),
            &Value::from(php_array![
                this.get("paymentGatewayMethodsProvider")?,
                "getMethods"
            ])
        ]
    )?]))
}
