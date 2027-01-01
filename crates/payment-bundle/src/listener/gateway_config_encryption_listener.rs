//! `GatewayConfigEncryptionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Listener/GatewayConfigEncryptionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Listener\GatewayConfigEncryptionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Sylius\Bundle\PaymentBundle\Listener\EntityEncryptionListener")
.import(&[r"Sylius\Bundle\PaymentBundle\Checker\GatewayConfigEncryptionCheckerInterface", r"Sylius\Component\Payment\Encryption\EntityEncrypterInterface"])
.property("private readonly GatewayConfigEncryptionCheckerInterface $gatewayConfigEncryptionChecker")
.method("__construct(\
                 EntityEncrypterInterface $entityEncrypter, string $entityClass, \
                 GatewayConfigEncryptionCheckerInterface $gatewayConfigEncryptionChecker)", constructor)
.method("protected supports(mixed $entity): bool", supports)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("gatewayConfigEncryptionChecker", args[2].clone())?;
    let entity_encrypter = &args[0];
    let entity_class = &args[1];
    this.call_of(
        r"Sylius\Bundle\PaymentBundle\Listener\EntityEncryptionListener",
        "__construct",
        &[entity_encrypter, entity_class],
    )?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    Ok(Value::from(
        this.call_of(
            r"Sylius\Bundle\PaymentBundle\Listener\EntityEncryptionListener",
            "supports",
            &[entity],
        )?
        .is_truthy()
            && this
                .get("gatewayConfigEncryptionChecker")?
                .call("isEncryptionEnabled", &[entity])?
                .is_truthy(),
    ))
}
