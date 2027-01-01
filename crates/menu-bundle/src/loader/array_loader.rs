//! `ArrayLoader`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Loader/ArrayLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Loader\ArrayLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Loader\LoaderInterface"])
        .import(&[r"Knp\Menu\FactoryInterface", r"Knp\Menu\ItemInterface"])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("load($data): ItemInterface", load)
        .method("supports($data): bool", supports)
        .method(
            "private fromArray(array $data, ?string $name = null): ItemInterface",
            from_array,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    if !this.call("supports", &[data])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Unsupported data. Expected an array but got %s"),
                &php::get_debug_type(&[data])?,
            ])?],
        )?);
    }
    this.call("fromArray", &[data])
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    php::is_array(&[data])
}

/// `fromArray()`.
fn from_array(this: &Value, args: &[Value]) -> Outcome {
    let mut data = args[0].clone();
    let mut name = args[1].clone();
    let children;
    name = match data.item(&Value::from("name"))? {
        Value::Null => name.clone(),
        value => value,
    };
    if data.has_item(&Value::from("children"))? {
        children = data.item(&Value::from("children"))?;
        php::unset(&mut data, &Value::from("children"))?;
    } else {
        children = Value::from(PhpArray::new());
    }
    let item = this.get("factory")?.call("createItem", &[&name, &data])?;
    for (child_name, child) in children.pairs()? {
        item.call(
            "addChild",
            &[&this.call("fromArray", &[&child, &child_name])?],
        )?;
    }
    Ok(item)
}
