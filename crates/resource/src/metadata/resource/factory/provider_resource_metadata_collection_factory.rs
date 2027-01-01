//! `ProviderResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/ProviderResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\ProviderResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\Operation",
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
            "private addDefaults(Operation $operation): Operation",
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
            let key = operation.call("getName", &[])?;
            operations.call("add", &[&key, &this.call("addDefaults", &[&operation])?])?;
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
    let mut operation = args[0].clone();
    if operation.call("getProvider", &[])?.is_null()
        && operation.is_a(r"Sylius\Resource\Metadata\GridAwareOperationInterface")
        && !operation.call("getGrid", &[])?.is_null()
    {
        operation = operation.call(
            "withProvider",
            &[&Value::from(
                r"Sylius\Resource\Grid\State\RequestGridProvider",
            )],
        )?;
    }
    if operation.call("getProvider", &[])?.is_null() {
        operation = operation.call(
            "withProvider",
            &[&Value::from(
                r"Sylius\Resource\Symfony\Request\State\Provider",
            )],
        )?;
    }
    Ok(operation)
}
