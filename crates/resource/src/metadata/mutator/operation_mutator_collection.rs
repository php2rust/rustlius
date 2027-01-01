//! `OperationMutatorCollection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Mutator/OperationMutatorCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Mutator\OperationMutatorCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Mutator\OperationMutatorCollectionInterface",
            r"Psr\Container\ContainerInterface",
        ])
        .import(&[r"Sylius\Resource\Metadata\OperationMutatorInterface"])
        .property("private array $mutators = []")
        .method(
            "add(string $operationName, OperationMutatorInterface $mutator): void",
            add,
        )
        .method("get(string $id): array", get)
        .method("has(string $id): bool", has)
        .register();
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let operation_name = &args[0];
    let mutator = &args[1];
    this.assign_item(
        "mutators",
        &[Some(operation_name.clone()), None],
        mutator.clone(),
    )?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    Ok(match this.get("mutators")?.item(id)? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    Ok(Value::from(this.get("mutators")?.has_item(id)?))
}
