//! `DynamicRegistry`.
//!
//! Upstream: payum/core/Payum/Core/Registry/DynamicRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Registry\DynamicRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Registry\RegistryInterface",
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Registry\GatewayFactoryRegistryInterface",
            r"Payum\Core\Registry\GatewayRegistryInterface",
        ])
        .import(&[
            r"Payum\Core\Model\GatewayConfigInterface",
            r"Payum\Core\Storage\StorageInterface",
        ])
        .property("private $gateways = []")
        .property("private $gatewayConfigStore")
        .property("private $gatewayFactoryRegistry")
        .property("private $backwardCompatibility = true")
        .method(
            "__construct(\
                 StorageInterface $gatewayConfigStore, GatewayFactoryRegistryInterface \
                 $gatewayFactoryRegistry)",
            constructor,
        )
        .method("getGatewayFactory($name)", get_gateway_factory)
        .method("getGatewayFactories()", get_gateway_factories)
        .method("getGateway($name)", get_gateway)
        .method("getGateways()", get_gateways)
        .method("getStorage($class)", get_storage)
        .method("getStorages()", get_storages)
        .setter(
            "setBackwardCompatibility($backwardCompatibility)",
            "backwardCompatibility",
        )
        .method(
            "protected createGateway(GatewayConfigInterface $gatewayConfig)",
            create_gateway,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let gateway_config_store = &args[0];
    let gateway_factory_registry = &args[1];
    this.set("gatewayConfigStore", gateway_config_store.clone())?;
    this.set("gatewayFactoryRegistry", gateway_factory_registry.clone())?;
    Ok(Value::Null)
}

/// `getGatewayFactory()`.
fn get_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if this.get("backwardCompatibility")?.is_truthy()
        && this
            .get("gatewayFactoryRegistry")?
            .is_a(r"Payum\Core\Registry\RegistryInterface")
    {
        return this
            .get("gatewayFactoryRegistry")?
            .call("getGatewayFactory", &[name]);
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("Gateway factory \"%s\" does not exist."),
            name,
        ])?],
    )?)
}

/// `getGatewayFactories()`.
fn get_gateway_factories(this: &Value, _: &[Value]) -> Outcome {
    if this.get("backwardCompatibility")?.is_truthy()
        && this
            .get("gatewayFactoryRegistry")?
            .is_a(r"Payum\Core\Registry\RegistryInterface")
    {
        return this
            .get("gatewayFactoryRegistry")?
            .call("getGatewayFactories", &[]);
    }
    Ok(Value::from(PhpArray::new()))
}

/// `getGateway()`.
fn get_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if php::array_key_exists(&[name, &this.get("gateways")?])?.is_truthy() {
        return this.get("gateways")?.item(name);
    }
    let mut gateway_configs = this.get("gatewayConfigStore")?.call(
        "findBy",
        &[&Value::from(php_array!["gatewayName" => name.clone()])],
    )?;
    if gateway_configs.is_truthy() {
        let gateway = this.call(
            "createGateway",
            &[&php::array_shift(&mut gateway_configs, &[])?],
        )?;
        this.assign_item("gateways", &[Some(name.clone())], gateway.clone())?;
        return Ok(gateway);
    }
    if this.get("backwardCompatibility")?.is_truthy()
        && this
            .get("gatewayFactoryRegistry")?
            .is_a(r"Payum\Core\Registry\RegistryInterface")
    {
        return this
            .get("gatewayFactoryRegistry")?
            .call("getGateway", &[name]);
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("Gateway \"%s\" does not exist."),
            name,
        ])?],
    )?)
}

/// `getGateways()`.
fn get_gateways(this: &Value, _: &[Value]) -> Outcome {
    if this.get("backwardCompatibility")?.is_truthy()
        && this
            .get("gatewayFactoryRegistry")?
            .is_a(r"Payum\Core\Registry\RegistryInterface")
    {
        return this.get("gatewayFactoryRegistry")?.call("getGateways", &[]);
    }
    let mut gateways = Value::from(PhpArray::new());
    for (_, gateway_config) in this
        .get("gatewayConfigStore")?
        .call("findBy", &[&Value::from(PhpArray::new())])?
        .pairs()?
    {
        php::assign(
            &mut gateways,
            &[Some(gateway_config.call("getGatewayName", &[])?)],
            this.call(
                "getGateway",
                &[&gateway_config.call("getGatewayName", &[])?],
            )?,
        )?;
    }
    Ok(gateways)
}

/// `getStorage()`.
fn get_storage(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    if this.get("backwardCompatibility")?.is_truthy()
        && this
            .get("gatewayFactoryRegistry")?
            .is_a(r"Payum\Core\Registry\RegistryInterface")
    {
        return this
            .get("gatewayFactoryRegistry")?
            .call("getStorage", &[class]);
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("Storage for given class \"%s\" does not exist."),
            &if php::is_object(&[class])?.is_truthy() {
                php::get_class(&[class])?
            } else {
                class.clone()
            },
        ])?],
    )?)
}

/// `getStorages()`.
fn get_storages(this: &Value, _: &[Value]) -> Outcome {
    if this.get("backwardCompatibility")?.is_truthy()
        && this
            .get("gatewayFactoryRegistry")?
            .is_a(r"Payum\Core\Registry\RegistryInterface")
    {
        return this.get("gatewayFactoryRegistry")?.call("getStorages", &[]);
    }
    Ok(Value::from(PhpArray::new()))
}

/// `createGateway()`.
fn create_gateway(this: &Value, args: &[Value]) -> Outcome {
    let gateway_config = &args[0];
    let factory;
    let mut config = gateway_config.call("getConfig", &[])?;
    if config.has_item(&Value::from("factory"))? {
        factory = this.get("gatewayFactoryRegistry")?.call(
            "getGatewayFactory",
            &[&config.item(&Value::from("factory"))?],
        )?;
        php::unset(&mut config, &Value::from("factory"))?;
    } else {
        factory = this.get("gatewayFactoryRegistry")?.call(
            "getGatewayFactory",
            &[&gateway_config.call("getFactoryName", &[])?],
        )?;
    }
    factory.call("create", &[&config])
}
