//! `PaymentMethodFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/PaymentMethodFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\PaymentMethodFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\PaymentMethodFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\PaymentMethodInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .property("private FactoryInterface $gatewayConfigFactory")
        .method(
            "__construct(\
                 FactoryInterface $decoratedFactory, FactoryInterface $gatewayConfigFactory)",
            constructor,
        )
        .method("createNew(): PaymentMethodInterface", create_new)
        .method(
            "createWithGateway(string $gatewayFactory): PaymentMethodInterface",
            create_with_gateway,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedFactory", args[0].clone())?;
    this.set("gatewayConfigFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("decoratedFactory")?.call("createNew", &[])
}

/// `createWithGateway()`.
fn create_with_gateway(this: &Value, args: &[Value]) -> Outcome {
    let gateway_factory = &args[0];
    let gateway_config = this.get("gatewayConfigFactory")?.call("createNew", &[])?;
    gateway_config.call("setFactoryName", &[gateway_factory])?;
    let payment_method = this.get("decoratedFactory")?.call("createNew", &[])?;
    payment_method.call("setGatewayConfig", &[&gateway_config])?;
    Ok(payment_method)
}
