//! `Parameters`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Parameters.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Parameters";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private $parameters")
        .setter("__construct(array $parameters = [])", "parameters")
        .getter("all(): array", "parameters")
        .method("keys(): array", keys)
        .method("get(string $key, $default = null)", get)
        .method("has(string $key): bool", has)
        .register();
}

/// `keys()`.
fn keys(this: &Value, _: &[Value]) -> Outcome {
    php::array_keys(&[&this.get("parameters")?])
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    let default = &args[1];
    Ok(if this.call("has", &[key])?.is_truthy() {
        this.get("parameters")?.item(key)?
    } else {
        default.clone()
    })
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    php::array_key_exists(&[key, &this.get("parameters")?])
}
