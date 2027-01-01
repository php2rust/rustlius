//! `ViewFactory`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/ViewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\ViewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\View\ViewFactoryInterface"])
        .property("private array $views = []")
        .method("add(array $views): void", add)
        .getter("all(): array", "views")
        .method("clear(): void", clear)
        .method("get(string $name): ViewInterface", get)
        .method("has(string $name): bool", has)
        .method("remove(string $name): void", remove)
        .method("set(string $name, ViewInterface $view): void", set)
        .register();
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let views = &args[0];
    for (name, view) in views.pairs()? {
        this.call("set", &[&name, &view])?;
    }
    Ok(Value::Null)
}

/// `clear()`.
fn clear(this: &Value, _: &[Value]) -> Outcome {
    this.set("views", Value::from(PhpArray::new()))?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.call("has", &[name])?.is_truthy() {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The view \"%s\" does not exist."),
                name,
            ])?],
        )?);
    }
    this.get("views")?.item(name)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(this.get("views")?.has_item(name)?))
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.unset_item("views", name)?;
    Ok(Value::Null)
}

/// `set()`.
fn set(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let view = &args[1];
    this.assign_item("views", &[Some(name.clone())], view.clone())?;
    Ok(Value::Null)
}
