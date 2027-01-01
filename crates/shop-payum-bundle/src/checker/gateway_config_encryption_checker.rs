//! `GatewayConfigEncryptionChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Checker/GatewayConfigEncryptionChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Checker\GatewayConfigEncryptionChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PaymentBundle\Checker\GatewayConfigEncryptionCheckerInterface",
        ])
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Checker\GatewayConfigEncryptionCheckerInterface",
            r"Sylius\Component\Payment\Model\GatewayConfigInterface",
        ])
        .property("private GatewayConfigEncryptionCheckerInterface $decorated")
        .method(
            "__construct(GatewayConfigEncryptionCheckerInterface $decorated)",
            constructor,
        )
        .method(
            "isEncryptionEnabled(GatewayConfigInterface $gatewayConfig): bool",
            is_encryption_enabled,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEncryptionEnabled()`.
fn is_encryption_enabled(this: &Value, args: &[Value]) -> Outcome {
    let gateway_config = &args[0];
    Ok(Value::from(
        this.get("decorated")?
            .call("isEncryptionEnabled", &[gateway_config])?
            .is_truthy()
            && !gateway_config.call("getUsePayum", &[])?.is_truthy(),
    ))
}
