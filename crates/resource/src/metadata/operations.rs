//! `Operations`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Operations.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Operations";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["IteratorAggregate", "Countable", "Traversable"])
        .import(&["Traversable"])
        .property("private array $operations = []")
        .method("__construct(array $operations = [])", constructor)
        .method("getIterator(): Traversable", get_iterator)
        .method("get(string $key): Operation", get)
        .method("add(string $key, Operation $value): self", add)
        .method("remove(string $key): self", remove)
        .method("has(string $key): bool", has)
        .method("count(): int", count)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let operations = &args[0];
    for (operation_name, operation) in operations.pairs()? {
        this.assign_item(
            "operations",
            &[None],
            Value::from(php_array![operation_name.clone(), operation.clone()]),
        )?;
    }
    Ok(Value::Null)
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    ({
        let this = this.clone();
        php::closure(move |_| {
            let this = &this;
            let mut yielded = Value::from(PhpArray::new());
            for (_, element) in this.get("operations")?.pairs()? {
                let list = element;
                let operation_name = list.item(&Value::from(0))?;
                let operation = list.item(&Value::from(1))?;
                php::assign(
                    &mut yielded,
                    &[Some(operation_name.clone())],
                    operation.clone(),
                )?;
            }
            construct("ArrayIterator", &[&yielded])
        })
    })
    .run(&[])
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    for (_, element) in this.get("operations")?.pairs()? {
        let list = element;
        let operation_name = list.item(&Value::from(0))?;
        let operation = list.item(&Value::from(1))?;
        if same(&operation_name, key) {
            return Ok(operation);
        }
    }
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from("No Operation with key \"%s\" was found"),
            key,
        ])?],
    )?)
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    let value = &args[1];
    for (i, element) in this.get("operations")?.pairs()? {
        let list = element;
        let operation_name = list.item(&Value::from(0))?;
        if same(&operation_name, key) {
            this.assign_item(
                "operations",
                &[Some(i.clone())],
                Value::from(php_array![key.clone(), value.clone()]),
            )?;
            return Ok(this.clone());
        }
    }
    this.assign_item(
        "operations",
        &[None],
        Value::from(php_array![key.clone(), value.clone()]),
    )?;
    Ok(this.clone())
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    for (i, element) in this.get("operations")?.pairs()? {
        let list = element;
        let operation_name = list.item(&Value::from(0))?;
        if same(&operation_name, key) {
            this.unset_item("operations", &i)?;
            return Ok(this.clone());
        }
    }
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from("Could not remove operation \"%s\"."),
            key,
        ])?],
    )?)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    for (_, element) in this.get("operations")?.pairs()? {
        let list = element;
        let operation_name = list.item(&Value::from(0))?;
        if same(&operation_name, key) {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `count()`.
fn count(this: &Value, _: &[Value]) -> Outcome {
    php::count(&[&this.get("operations")?])
}
