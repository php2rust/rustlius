//! `ContainerAwareRegistry`.
//!
//! Upstream: payum/payum-bundle/ContainerAwareRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\ContainerAwareRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Registry\AbstractRegistry")
        .import(&[r"Symfony\Component\DependencyInjection\ContainerInterface"])
        .property("private ContainerInterface $container")
        .method(
            "__construct(\
                 array $gateways, array $storages, array $gatewayFactories, ContainerInterface \
                 $container)",
            constructor,
        )
        .method("protected getService($id): ?object", get_service)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let gateways = &args[0];
    let storages = &args[1];
    let gateway_factories = &args[2];
    let container = &args[3];
    this.call_of(
        r"Payum\Core\Registry\AbstractRegistry",
        "__construct",
        &[gateways, storages, gateway_factories],
    )?;
    this.set("container", container.clone())?;
    Ok(Value::Null)
}

/// `getService()`.
fn get_service(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.get("container")?.call("get", &[id])
}
