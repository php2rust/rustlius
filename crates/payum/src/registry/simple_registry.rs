//! `SimpleRegistry`.
//!
//! Upstream: payum/core/Payum/Core/Registry/SimpleRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Registry\SimpleRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Registry\AbstractRegistry")
        .import(&[r"Payum\Core\GatewayInterface"])
        .property("protected $initializedStorageExtensions")
        .property("protected $addStorageExtensions = true")
        .setter("setAddStorageExtensions($bool)", "addStorageExtensions")
        .method("getGateway($name)", get_gateway)
        .method("protected getService($id)", get_service)
        .method(
            "protected addStorageToGateway($name, GatewayInterface $gateway)",
            add_storage_to_gateway,
        )
        .register();
}

/// `getGateway()`.
fn get_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let gateway = this.call_of(
        r"Payum\Core\Registry\AbstractRegistry",
        "getGateway",
        &[name],
    )?;
    if this.get("addStorageExtensions")?.is_truthy() {
        this.call("addStorageToGateway", &[name, &gateway])?;
    }
    Ok(gateway)
}

/// `getService()`.
fn get_service(_: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    Ok(id.clone())
}

/// `addStorageToGateway()`.
fn add_storage_to_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let gateway = &args[1];
    if loose(
        &Value::from(false),
        &Value::from(gateway.is_a(r"Payum\Core\Gateway")),
    ) {
        return Ok(Value::Null);
    }
    if this.get("initializedStorageExtensions")?.has_item(name)? {
        return Ok(Value::Null);
    }
    for (_, storage) in this.call("getStorages", &[])?.pairs()? {
        gateway.call(
            "addExtension",
            &[&construct(
                r"Payum\Core\Extension\StorageExtension",
                &[&storage],
            )?],
        )?;
    }
    this.assign_item(
        "initializedStorageExtensions",
        &[Some(name.clone())],
        Value::from(true),
    )?;
    Ok(Value::Null)
}
