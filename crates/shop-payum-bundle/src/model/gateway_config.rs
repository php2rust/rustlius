//! `GatewayConfig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Model/GatewayConfig.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Model\GatewayConfig";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Payment\Model\GatewayConfig")
        .implements(&[
            r"Sylius\Bundle\PayumBundle\Model\GatewayConfigInterface",
            r"Payum\Core\Security\CryptedInterface",
            r"Payum\Core\Model\GatewayConfigInterface",
        ])
        .import(&[r"Payum\Core\Security\CypherInterface"])
        .property("protected array $decryptedConfig = []")
        .property("protected bool $usePayum = true")
        .method("__construct()", constructor)
        .getter("getUsePayum(): bool", "usePayum")
        .setter("setUsePayum(bool $usePayum): void", "usePayum")
        .method("getConfig(): array", get_config)
        .method("setConfig(array $config): void", set_config)
        .method("decrypt(CypherInterface $cypher): void", decrypt)
        .method("encrypt(CypherInterface $cypher): void", encrypt)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Payment\Model\GatewayConfig",
        "__construct",
        &[],
    )?;
    Ok(Value::Null)
}

/// `getConfig()`.
fn get_config(this: &Value, _: &[Value]) -> Outcome {
    if this.get("config")?.has_item(&Value::from("encrypted"))? {
        return this.get("decryptedConfig");
    }
    this.get("config")
}

/// `setConfig()`.
fn set_config(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    this.set("config", config.clone())?;
    this.set("decryptedConfig", config.clone())?;
    Ok(Value::Null)
}

/// `decrypt()`.
fn decrypt(this: &Value, args: &[Value]) -> Outcome {
    let cypher = &args[0];
    if !this
        .get("config")?
        .item(&Value::from("encrypted"))?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    for (name, value) in this.get("config")?.pairs()? {
        if loose(&Value::from("encrypted"), &name) || php::is_bool(&[&value])?.is_truthy() {
            this.assign_item("decryptedConfig", &[Some(name)], value)?;
            continue;
        }
        this.assign_item(
            "decryptedConfig",
            &[Some(name)],
            cypher.call("decrypt", &[&value])?,
        )?;
    }
    Ok(Value::Null)
}

/// `encrypt()`.
fn encrypt(this: &Value, args: &[Value]) -> Outcome {
    let cypher = &args[0];
    this.assign_item(
        "decryptedConfig",
        &[Some("encrypted".into())],
        Value::from(true),
    )?;
    for (name, value) in this.get("decryptedConfig")?.pairs()? {
        if loose(&Value::from("encrypted"), &name) || php::is_bool(&[&value])?.is_truthy() {
            this.assign_item("config", &[Some(name)], value)?;
            continue;
        }
        this.assign_item("config", &[Some(name)], cypher.call("encrypt", &[&value])?)?;
    }
    Ok(Value::Null)
}
