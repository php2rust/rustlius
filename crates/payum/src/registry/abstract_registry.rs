//! `AbstractRegistry`.
//!
//! Upstream: payum/core/Payum/Core/Registry/AbstractRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Registry\AbstractRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[
            r"Payum\Core\Registry\RegistryInterface",
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Registry\GatewayFactoryRegistryInterface",
            r"Payum\Core\Registry\GatewayRegistryInterface",
        ])
        .property("protected $gateways")
        .property("protected $storages")
        .property("protected $gatewayFactories")
        .method(
            "__construct(\
                 array $gateways = [], array $storages = [], array $gatewayFactories = [])",
            constructor,
        )
        .method("protected getService($id)", |_, _| {
            Err(php::abstract_method(
                r"Payum\Core\Registry\AbstractRegistry",
                "getService",
            ))
        })
        .method("getStorage($class)", get_storage)
        .method("getStorages()", get_storages)
        .method("getGateway($name)", get_gateway)
        .method("getGateways()", get_gateways)
        .method("getGatewayFactory($name)", get_gateway_factory)
        .method("getGatewayFactories()", get_gateway_factories)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let gateways = &args[0];
    let storages = &args[1];
    let gateway_factories = &args[2];
    this.set("gateways", gateways.clone())?;
    this.set("storages", storages.clone())?;
    this.set("gatewayFactories", gateway_factories.clone())?;
    Ok(Value::Null)
}

/// `getStorage()`.
fn get_storage(this: &Value, args: &[Value]) -> Outcome {
    let mut class = args[0].clone();
    class = if php::is_object(&[&class])?.is_truthy() {
        php::get_class(&[&class])?
    } else {
        class.clone()
    };
    if php::class_exists(&[&class])?.is_truthy() {
        if php::interface_exists(&[&Value::from(r"Doctrine\Persistence\Proxy")])?.is_truthy() {
            let rc = construct("ReflectionClass", &[&class])?;
            if rc
                .call(
                    "implementsInterface",
                    &[&Value::from(r"Doctrine\Persistence\Proxy")],
                )?
                .is_truthy()
            {
                class = rc.call("getParentClass", &[])?.call("getName", &[])?;
            }
        } else if php::interface_exists(&[&Value::from(r"Doctrine\Common\Persistence\Proxy")])?
            .is_truthy()
        {
            let rc = construct("ReflectionClass", &[&class])?;
            if rc
                .call(
                    "implementsInterface",
                    &[&Value::from(r"Doctrine\Common\Persistence\Proxy")],
                )?
                .is_truthy()
            {
                class = rc.call("getParentClass", &[])?.call("getName", &[])?;
            }
        }
    }
    if !this.get("storages")?.has_item(&class)? {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "A storage for model %s was not registered. There are storages for next \
                 models: %s.",
                ),
                &class,
                &php::implode(&[
                    &Value::from(", "),
                    &php::array_keys(&[&this.get("storages")?])?,
                ])?,
            ])?],
        )?);
    }
    this.call("getService", &[&this.get("storages")?.item(&class)?])
}

/// `getStorages()`.
fn get_storages(this: &Value, _: &[Value]) -> Outcome {
    let mut storages = Value::from(PhpArray::new());
    for (model_class, storage_id) in this.get("storages")?.pairs()? {
        php::assign(
            &mut storages,
            &[Some(model_class.clone())],
            this.call("getService", &[&storage_id])?,
        )?;
    }
    Ok(storages)
}

/// `getGateway()`.
fn get_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.get("gateways")?.has_item(name)? {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Gateway \"%s\" does not exist."),
                name,
            ])?],
        )?);
    }
    this.call("getService", &[&this.get("gateways")?.item(name)?])
}

/// `getGateways()`.
fn get_gateways(this: &Value, _: &[Value]) -> Outcome {
    let mut gateways = Value::from(PhpArray::new());
    for (name, _) in this.get("gateways")?.pairs()? {
        php::assign(
            &mut gateways,
            &[Some(name.clone())],
            this.call("getGateway", &[&name])?,
        )?;
    }
    Ok(gateways)
}

/// `getGatewayFactory()`.
fn get_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.get("gatewayFactories")?.has_item(name)? {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Gateway factory \"%s\" does not exist."),
                name,
            ])?],
        )?);
    }
    this.call("getService", &[&this.get("gatewayFactories")?.item(name)?])
}

/// `getGatewayFactories()`.
fn get_gateway_factories(this: &Value, _: &[Value]) -> Outcome {
    let mut gateway_factories = Value::from(PhpArray::new());
    for (name, _) in this.get("gatewayFactories")?.pairs()? {
        php::assign(
            &mut gateway_factories,
            &[Some(name.clone())],
            this.call("getGatewayFactory", &[&name])?,
        )?;
    }
    Ok(gateway_factories)
}
