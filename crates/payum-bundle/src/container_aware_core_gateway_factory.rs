//! `ContainerAwareCoreGatewayFactory`.
//!
//! Upstream: payum/payum-bundle/ContainerAwareCoreGatewayFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\ContainerAwareCoreGatewayFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\CoreGatewayFactory")
        .import(&[
            r"Payum\Core\Bridge\Spl\ArrayObject",
            r"Symfony\Component\DependencyInjection\ContainerInterface",
        ])
        .property("private ContainerInterface $container")
        .method(
            "__construct(ContainerInterface $container, array $defaultConfig = [])",
            constructor,
        )
        .method(
            "protected buildClosures(ArrayObject $config): void",
            build_closures,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let container = &args[0];
    let default_config = &args[1];
    this.set("container", container.clone())?;
    this.call_of(
        r"Payum\Core\CoreGatewayFactory",
        "__construct",
        &[default_config],
    )?;
    Ok(Value::Null)
}

/// `buildClosures()`: `%name%` is a parameter and `@name` a service.
fn build_closures(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    let container = this.get("container")?;
    for (name, value) in config.pairs()? {
        let Value::String(text) = &value else {
            continue;
        };
        let text = text.to_string_lossy();
        let mut value = value.clone();
        if let Some(parameter) = parameter_name(&text) {
            value = container.call("getParameter", &[&Value::from(parameter)])?;
            config.call("offsetSet", &[&name, &value])?;
        }
        let Value::String(text) = &value else {
            continue;
        };
        if let Some(id) = text.to_string_lossy().strip_prefix('@')
            && container.call("has", &[&Value::from(id)])?.is_truthy()
        {
            let service = container.call("get", &[&Value::from(id)])?;
            config.call("offsetSet", &[&name, &service])?;
        }
    }
    this.call_of(r"Payum\Core\CoreGatewayFactory", "buildClosures", &[config])
}

/// The name in `%name%`.
fn parameter_name(text: &str) -> Option<&str> {
    let name = text.strip_prefix('%')?.strip_suffix('%')?;
    (!name.contains('\n')).then_some(name)
}
