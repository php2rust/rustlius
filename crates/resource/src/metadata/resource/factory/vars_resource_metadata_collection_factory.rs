//! `VarsResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/VarsResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\VarsResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\HttpOperation",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private ResourceMetadataCollectionFactoryInterface $decorated")
        .method(
            "__construct(ResourceMetadataCollectionFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private addDefaults(ResourceMetadata $resource, HttpOperation $operation): Operation",
            add_defaults,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_collection_metadata =
        this.get("decorated")?.call("create", &[resource_class])?;
    for (i, mut resource) in resource_collection_metadata
        .call("getIterator", &[])?
        .pairs()?
    {
        let operations = match resource.call("getOperations", &[])? {
            Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
            value => value,
        };
        for (_, operation) in operations.pairs()? {
            if !operation.is_a(r"Sylius\Resource\Metadata\HttpOperation") {
                continue;
            }
            let key = operation.call("getName", &[])?;
            operations.call(
                "add",
                &[&key, &this.call("addDefaults", &[&resource, &operation])?],
            )?;
        }
        resource = resource.call("withOperations", &[&operations])?;
        php::assign(
            &mut resource_collection_metadata,
            &[Some(i.clone())],
            resource.clone(),
        )?;
    }
    Ok(resource_collection_metadata)
}

/// `addDefaults()`.
fn add_defaults(_: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let operation = &args[1];
    let resource_vars = resource.call("getVars", &[])?;
    if resource_vars.is_null() {
        return Ok(operation.clone());
    }
    operation.call(
        "withVars",
        &[&php::array_merge(&[
            &resource_vars,
            &match operation.call("getVars", &[])? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
        ])?],
    )
}
