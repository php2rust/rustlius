//! `ResourceClassList`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/ResourceClassList.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Resource\ResourceClassList";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["IteratorAggregate", "Countable", "Traversable"])
        .import(&["Traversable"])
        .property("private readonly array $classes")
        .method("__construct(array $classes = [])", constructor)
        .method("getIterator(): Traversable", get_iterator)
        .method("count(): int", count)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("classes", args[0].clone())?;
    Ok(Value::Null)
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    construct("ArrayIterator", &[&this.get("classes")?])
}

/// `count()`.
fn count(this: &Value, _: &[Value]) -> Outcome {
    php::count(&[&this.get("classes")?])
}
