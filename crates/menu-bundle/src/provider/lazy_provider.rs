//! `LazyProvider`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Provider/LazyProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Provider\LazyProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Provider\MenuProviderInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .property("private array $builders")
        .method("__construct(array $builders)", constructor)
        .method("get(string $name, array $options = []): ItemInterface", get)
        .method("has(string $name, array $options = []): bool", has)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("builders", args[0].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let options = &args[1];
    if !this.get("builders")?.has_item(name)? {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The menu \"%s\" is not defined."),
                name,
            ])?],
        )?);
    }
    let mut builder = this.get("builders")?.item(name)?;
    if php::is_array(&[&builder])?.is_truthy()
        && builder.has_item(&Value::from(0))?
        && builder.item(&Value::from(0))?.is_a("Closure")
    {
        {
            let value = builder.item(&Value::from(0))?.run(&[])?;
            php::assign(&mut builder, &[Some(Value::from(0))], value)?;
        }
    }
    if !php::is_callable(&[&builder])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "Invalid menu builder for \"%s\". A callable or a factory for an object \
                 callable are expected.",
                ),
                name,
            ])?],
        )?);
    }
    builder.run(&[options])
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(this.get("builders")?.has_item(name)?))
}
