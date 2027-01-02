//! `GatewayFactoryBuilder`.
//!
//! Upstream: payum/payum-bundle/Builder/GatewayFactoryBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Builder\GatewayFactoryBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Payum\Core\GatewayFactoryInterface"])
        .property("private $gatewayFactoryClass")
        .setter("__construct($gatewayFactoryClass)", "gatewayFactoryClass")
        .method("__invoke(...$arguments)", invoke)
        .method(
            "build(array $defaultConfig, GatewayFactoryInterface $coreGatewayFactory)",
            build,
        )
        .register();
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    this.call("build", &args.iter().collect::<Vec<_>>())
}

/// `build()`.
fn build(this: &Value, args: &[Value]) -> Outcome {
    let default_config = &args[0];
    let core_gateway_factory = &args[1];
    let gateway_factory_class = this.get("gatewayFactoryClass")?;
    construct(
        &gateway_factory_class.text()?,
        &[default_config, core_gateway_factory],
    )
}
