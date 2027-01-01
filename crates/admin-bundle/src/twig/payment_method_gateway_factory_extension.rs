//! `PaymentMethodGatewayFactoryExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/PaymentMethodGatewayFactoryExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\PaymentMethodGatewayFactoryExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Twig\Extension\AbstractExtension")
.import(&[r"Sylius\Component\Payment\Checker\PaymentMethodGatewayFactoryCheckerInterface"])
.property("private readonly PaymentMethodGatewayFactoryCheckerInterface $paymentMethodGatewayFactoryChecker")
.method("__construct(\
                 PaymentMethodGatewayFactoryCheckerInterface \
                 $paymentMethodGatewayFactoryChecker)", constructor)
.method("getFunctions(): array", get_functions)
.method("hasPaymentMethodWithGatewayFactory(string $factoryName): bool", has_payment_method_with_gateway_factory)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodGatewayFactoryChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_has_payment_method_with_gateway_factory"),
            &Value::from(php_array![
                this.clone(),
                "hasPaymentMethodWithGatewayFactory"
            ])
        ]
    )?]))
}

/// `hasPaymentMethodWithGatewayFactory()`.
fn has_payment_method_with_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let factory_name = &args[0];
    this.get("paymentMethodGatewayFactoryChecker")?
        .call("hasPaymentMethodWithGatewayFactory", &[factory_name])
}
