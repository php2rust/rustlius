//! `DataBag`.
//!
//! Upstream: sylius/twig-hooks/src/Bag/DataBag.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Bag\DataBag";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Bag\DataBagInterface", "ArrayAccess"])
        .property("private array $container")
        .method("__construct(array $container = [])", constructor)
        .method("offsetExists(mixed $offset): bool", offset_exists)
        .method("offsetGet(mixed $offset): mixed", offset_get)
        .method("offsetSet(mixed $offset, mixed $value): void", offset_set)
        .method("offsetUnset(mixed $offset): void", offset_unset)
        .method("__get(string $name): mixed", get)
        .method("has(string $name): bool", has)
        .getter("all(): array", "container")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("container", args[0].clone())?;
    let container = &args[0];
    for (key, _) in container.pairs()? {
        if !php::is_string(&[&key])?.is_truthy() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&Value::from("The key must be a string.")],
            )?);
        }
    }
    Ok(Value::Null)
}

/// `offsetExists()`.
fn offset_exists(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    Ok(Value::from(this.get("container")?.has_item(offset)?))
}

/// `offsetGet()`.
fn offset_get(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    this.get("container")?.item(offset)
}

/// `offsetSet()`.
fn offset_set(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let value = &args[1];
    if !php::is_string(&[offset])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("The offset must be a string.")],
        )?);
    }
    if same(&Value::from(""), offset) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("The offset must not be an empty string.")],
        )?);
    }
    this.assign_item("container", &[Some(offset.clone())], value.clone())?;
    Ok(Value::Null)
}

/// `offsetUnset()`.
fn offset_unset(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    this.unset_item("container", offset)?;
    Ok(Value::Null)
}

/// `__get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.get("container")?.item(name)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("offsetExists", &[name])
}
