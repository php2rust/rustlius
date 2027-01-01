//! `PsrProvider`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Provider/PsrProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Provider\PsrProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Provider\MenuProviderInterface"])
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Psr\Container\ContainerInterface",
        ])
        .property("private ContainerInterface $container")
        .method("__construct(ContainerInterface $container)", constructor)
        .method("get(string $name, array $options = []): ItemInterface", get)
        .method("has(string $name, array $options = []): bool", has)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("container", args[0].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.get("container")?.call("has", &[name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The menu \"%s\" is not defined."),
                name,
            ])?],
        )?);
    }
    this.get("container")?.call("get", &[name])
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.get("container")?.call("has", &[name])
}
