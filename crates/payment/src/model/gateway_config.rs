//! `GatewayConfig`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Model/GatewayConfig.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Model\GatewayConfig";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Model\GatewayConfigInterface",
            r"Sylius\Component\Payment\Encryption\EncryptionAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected mixed $id = null")
        .property("protected ?string $factoryName = null")
        .property("protected ?string $gatewayName = null")
        .property("protected array $config")
        .method("__construct()", constructor)
        .getter("getId(): mixed", "id")
        .getter("getGatewayName(): ?string", "gatewayName")
        .setter("setGatewayName($gatewayName): void", "gatewayName")
        .method("getFactoryName(): ?string", get_factory_name)
        .setter("setFactoryName($factoryName): void", "factoryName")
        .getter("getConfig(): array", "config")
        .setter("setConfig(array $config): void", "config")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("config", Value::from(PhpArray::new()))?;
    Ok(Value::Null)
}

/// `getFactoryName()`.
fn get_factory_name(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("factoryName")? {
        Value::Null => match this.get("config")?.item(&Value::from("factory"))? {
            Value::Null => Value::Null,
            value => value,
        },
        value => value,
    })
}
