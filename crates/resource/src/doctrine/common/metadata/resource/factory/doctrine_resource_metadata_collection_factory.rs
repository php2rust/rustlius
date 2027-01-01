//! `DoctrineResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Doctrine/Common/Metadata/Resource/Factory/DoctrineResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Doctrine\Common\Metadata\Resource\Factory\DoctrineResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private RegistryInterface $resourceRegistry")
        .property("private ResourceMetadataCollectionFactoryInterface $decorated")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, \
                 ResourceMetadataCollectionFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private addDefaults(ResourceMetadata $resource, Operation $operation): Operation",
            add_defaults,
        )
        .method(
            "private getProcessor(Operation $operation): callable|string",
            get_processor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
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
fn add_defaults(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let mut operation = args[1].clone();
    let metadata = this.get("resourceRegistry")?.call(
        "get",
        &[&match resource.call("getAlias", &[])? {
            Value::Null => "".into(),
            value => value,
        }],
    )?;
    let driver = metadata.call("getDriver", &[])?;
    if driver.is_truthy()
        && php::str_starts_with(&[&driver, &Value::from("doctrine/")])?.is_truthy()
    {
        operation = operation.call(
            "withProcessor",
            &[&this.call("getProcessor", &[&operation])?],
        )?;
    }
    Ok(operation)
}

/// `getProcessor()`.
fn get_processor(_: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let processor = operation.call("getProcessor", &[])?;
    if !processor.is_null() {
        return Ok(processor);
    }
    if operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface") {
        return Ok(r"Sylius\Resource\Doctrine\Common\State\RemoveProcessor".into());
    }
    Ok(r"Sylius\Resource\Doctrine\Common\State\PersistProcessor".into())
}
