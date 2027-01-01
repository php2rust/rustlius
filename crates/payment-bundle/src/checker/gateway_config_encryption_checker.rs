//! `GatewayConfigEncryptionChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Checker/GatewayConfigEncryptionChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Checker\GatewayConfigEncryptionChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PaymentBundle\Checker\GatewayConfigEncryptionCheckerInterface",
        ])
        .import(&[r"Sylius\Component\Payment\Model\GatewayConfigInterface"])
        .property("private array $disabledGatewayFactories")
        .method("__construct(array $disabledGatewayFactories)", constructor)
        .method(
            "isEncryptionEnabled(GatewayConfigInterface $gatewayConfig): bool",
            is_encryption_enabled,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("disabledGatewayFactories", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEncryptionEnabled()`.
fn is_encryption_enabled(this: &Value, args: &[Value]) -> Outcome {
    let gateway_config = &args[0];
    Ok(Value::from(
        !php::in_array(&[
            &gateway_config.call("getFactoryName", &[])?,
            &this.get("disabledGatewayFactories")?,
            &Value::from(true),
        ])?
        .is_truthy(),
    ))
}
