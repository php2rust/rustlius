//! `Context`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Context/Context.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Context\Context";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["IteratorAggregate", "Traversable"])
        .import(&["Traversable"])
        .property("private array $optionMap")
        .method("__construct(object ...$options)", constructor)
        .method("with(object ...$options): self", with)
        .method("without(string ...$optionClasses): self", without)
        .method("get(string $optionClass): ?object", get)
        .method("getIterator(): Traversable", get_iterator)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let options = php::rest(args, 0);
    let mut map = Value::from(PhpArray::new());
    for (_, option) in options.pairs()? {
        php::assign(
            &mut map,
            &[Some(php::get_class(&[&option])?)],
            option.clone(),
        )?;
    }
    this.set("optionMap", map.clone())?;
    Ok(Value::Null)
}

/// `with()`.
fn with(this: &Value, args: &[Value]) -> Outcome {
    let options = php::rest(args, 0);
    construct(
        r"Sylius\Resource\Context\Context",
        &php::values(&php::array_merge(&[
            &php::to_array(&php::array_values(&[&this.get("optionMap")?])?)?,
            &php::to_array(&options)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )
}

/// `without()`.
fn without(this: &Value, args: &[Value]) -> Outcome {
    let option_classes = php::rest(args, 0);
    let mut option_map = this.get("optionMap")?;
    for (_, option_class) in option_classes.pairs()? {
        php::unset(&mut option_map, &option_class)?;
    }
    construct(
        r"Sylius\Resource\Context\Context",
        &php::values(&php::array_values(&[&option_map])?)?
            .iter()
            .collect::<Vec<_>>(),
    )
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let option_class = &args[0];
    let option = this.get("optionMap")?.item(option_class)?;
    Ok(option)
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    let options = php::array_values(&[&this.get("optionMap")?])?;
    construct("ArrayIterator", &[&options])
}
