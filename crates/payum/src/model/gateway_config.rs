//! `GatewayConfig`.
//!
//! Upstream: payum/core/Payum/Core/Model/GatewayConfig.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\GatewayConfig";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Model\GatewayConfigInterface",
            r"Payum\Core\Security\CryptedInterface",
        ])
        .import(&[r"Payum\Core\Security\CypherInterface"])
        .property("protected $factoryName")
        .property("protected $gatewayName")
        .property("protected $config")
        .property("protected $decryptedConfig")
        .method("__construct()", constructor)
        .getter("getFactoryName()", "factoryName")
        .setter("setFactoryName($factoryName)", "factoryName")
        .getter("getGatewayName()", "gatewayName")
        .setter("setGatewayName($gatewayName)", "gatewayName")
        .method("getConfig()", get_config)
        .method("setConfig(array $config)", set_config)
        .method("decrypt(CypherInterface $cypher)", decrypt)
        .method("encrypt(CypherInterface $cypher)", encrypt)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("config", Value::from(PhpArray::new()))?;
    this.set("decryptedConfig", Value::from(PhpArray::new()))?;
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
