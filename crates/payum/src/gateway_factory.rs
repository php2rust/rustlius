//! `GatewayFactory`.
//!
//! Upstream: payum/core/Payum/Core/GatewayFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\GatewayFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\GatewayFactoryInterface"])
        .import(&[r"Payum\Core\Bridge\Spl\ArrayObject"])
        .property("protected $coreGatewayFactory")
        .property("protected $defaultConfig")
        .method(
            "__construct(\
                 array $defaultConfig = [], ?GatewayFactoryInterface $coreGatewayFactory = \
                 null)",
            constructor,
        )
        .method("create(array $config = [])", create)
        .method("createConfig(array $config = [])", create_config)
        .method(
            "protected populateConfig(ArrayObject $config)",
            populate_config,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let default_config = &args[0];
    let core_gateway_factory = &args[1];
    this.set(
        "coreGatewayFactory",
        match core_gateway_factory.clone() {
            value if value.is_truthy() => value,
            _ => construct(r"Payum\Core\CoreGatewayFactory", &[])?,
        },
    )?;
    this.set("defaultConfig", default_config.clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    this.get("coreGatewayFactory")?
        .call("create", &[&this.call("createConfig", &[config])?])
}

/// `createConfig()`.
fn create_config(this: &Value, args: &[Value]) -> Outcome {
    let mut config = args[0].clone();
    config = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&config],
    )?;
    config.call("defaults", &[&this.get("defaultConfig")?])?;
    config.call(
        "defaults",
        &[&this
            .get("coreGatewayFactory")?
            .call("createConfig", &[&php::to_array(&config)?])?],
    )?;
    this.call("populateConfig", &[&config])?;
    php::to_array(&config)
}

/// `populateConfig()`.
fn populate_config(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
