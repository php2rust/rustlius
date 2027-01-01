//! `ResourceMutatorCollection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Mutator/ResourceMutatorCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Mutator\ResourceMutatorCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Mutator\ResourceMutatorCollectionInterface",
            r"Psr\Container\ContainerInterface",
        ])
        .import(&[r"Sylius\Resource\Metadata\ResourceMutatorInterface"])
        .property("private array $mutators = []")
        .method(
            "add(string $resourceClass, ResourceMutatorInterface $mutator): void",
            add,
        )
        .method("get(string $id): array", get)
        .method("has(string $id): bool", has)
        .register();
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mutator = &args[1];
    this.assign_item(
        "mutators",
        &[Some(resource_class.clone()), None],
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
