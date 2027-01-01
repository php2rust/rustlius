//! `PaymentMethodGatewayFactoryChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Checker/PaymentMethodGatewayFactoryChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Checker\PaymentMethodGatewayFactoryChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Checker\PaymentMethodGatewayFactoryCheckerInterface",
        ])
        .import(&[r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface"])
        .property("private readonly PaymentMethodRepositoryInterface $paymentMethodRepository")
        .method(
            "__construct(PaymentMethodRepositoryInterface $paymentMethodRepository)",
            constructor,
        )
        .method(
            "hasPaymentMethodWithGatewayFactory(string $factoryName): bool",
            has_payment_method_with_gateway_factory,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `hasPaymentMethodWithGatewayFactory()`.
fn has_payment_method_with_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let factory_name = &args[0];
    Ok(Value::from(ops::less(
        &Value::from(0),
        &this
            .get("paymentMethodRepository")?
            .call("countByGatewayFactoryName", &[factory_name])?,
    )))
}
