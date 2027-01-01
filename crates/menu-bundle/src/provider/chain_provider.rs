//! `ChainProvider`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Provider/ChainProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Provider\ChainProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Provider\MenuProviderInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .property("private iterable $providers")
        .setter("__construct(iterable $providers)", "providers")
        .method("get(string $name, array $options = []): ItemInterface", get)
        .method("has(string $name, array $options = []): bool", has)
        .register();
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let options = &args[1];
    for (_, provider) in this.get("providers")?.pairs()? {
        if provider.call("has", &[name, options])?.is_truthy() {
            return provider.call("get", &[name, options]);
        }
    }
    Err(php::exception(
        "InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("The menu \"%s\" is not defined."),
            name,
        ])?],
    )?)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let options = &args[1];
    for (_, provider) in this.get("providers")?.pairs()? {
        if provider.call("has", &[name, options])?.is_truthy() {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
