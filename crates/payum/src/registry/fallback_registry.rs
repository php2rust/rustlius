//! `FallbackRegistry`.
//!
//! Upstream: payum/core/Payum/Core/Registry/FallbackRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Registry\FallbackRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Registry\RegistryInterface",
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Registry\GatewayFactoryRegistryInterface",
            r"Payum\Core\Registry\GatewayRegistryInterface",
        ])
        .property("private $registry")
        .property("private $fallbackRegistry")
        .method(
            "__construct(RegistryInterface $registry, RegistryInterface $fallbackRegistry)",
            constructor,
        )
        .method("getGatewayFactory($name)", get_gateway_factory)
        .method("getGatewayFactories()", get_gateway_factories)
        .method("getGateway($name)", get_gateway)
        .method("getGateways()", get_gateways)
        .method("getStorage($class)", get_storage)
        .method("getStorages()", get_storages)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let registry = &args[0];
    let fallback_registry = &args[1];
    this.set("registry", registry.clone())?;
    this.set("fallbackRegistry", fallback_registry.clone())?;
    Ok(Value::Null)
}

/// `getGatewayFactory()`.
fn get_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    match php::attempt(|| this.get("registry")?.call("getGatewayFactory", &[name])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(&thrown, &[r"Payum\Core\Exception\InvalidArgumentException"]) =>
        {
            return this
                .get("fallbackRegistry")?
                .call("getGatewayFactory", &[name]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getGatewayFactories()`.
fn get_gateway_factories(this: &Value, _: &[Value]) -> Outcome {
    php::array_replace(&[
        &this
            .get("fallbackRegistry")?
            .call("getGatewayFactories", &[])?,
        &this.get("registry")?.call("getGatewayFactories", &[])?,
    ])
}

/// `getGateway()`.
fn get_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    match php::attempt(|| this.get("registry")?.call("getGateway", &[name])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(&thrown, &[r"Payum\Core\Exception\InvalidArgumentException"]) =>
        {
            return this.get("fallbackRegistry")?.call("getGateway", &[name]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getGateways()`.
fn get_gateways(this: &Value, _: &[Value]) -> Outcome {
    php::array_replace(&[
        &this.get("fallbackRegistry")?.call("getGateways", &[])?,
        &this.get("registry")?.call("getGateways", &[])?,
    ])
}

/// `getStorage()`.
fn get_storage(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    match php::attempt(|| this.get("registry")?.call("getStorage", &[class])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(&thrown, &[r"Payum\Core\Exception\InvalidArgumentException"]) =>
        {
            return this.get("fallbackRegistry")?.call("getStorage", &[class]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getStorages()`.
fn get_storages(this: &Value, _: &[Value]) -> Outcome {
    php::array_replace(&[
        &this.get("fallbackRegistry")?.call("getStorages", &[])?,
        &this.get("registry")?.call("getStorages", &[])?,
    ])
}
