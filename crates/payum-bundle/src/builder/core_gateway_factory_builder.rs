//! `CoreGatewayFactoryBuilder`.
//!
//! Upstream: payum/payum-bundle/Builder/CoreGatewayFactoryBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Builder\CoreGatewayFactoryBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Payum\Bundle\PayumBundle\ContainerAwareCoreGatewayFactory",
            r"Symfony\Component\DependencyInjection\ContainerInterface",
        ])
        .property("private ContainerInterface $container")
        .setter("__construct(ContainerInterface $container)", "container")
        .method("__invoke(...$arguments)", invoke)
        .method(
            "build(array $defaultConfig): ContainerAwareCoreGatewayFactory",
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
    construct(
        r"Payum\Bundle\PayumBundle\ContainerAwareCoreGatewayFactory",
        &[&this.get("container")?, default_config],
    )
}
