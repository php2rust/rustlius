//! `FactoryResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/FactoryResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\FactoryResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\FactoryAwareOperationInterface",
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\ResourceMetadata",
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
            "private addDefaults(\
                 MetadataInterface $resourceConfiguration, ResourceMetadata $resource, \
                 FactoryAwareOperationInterface $operation): FactoryAwareOperationInterface",
            add_defaults,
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
        let resource_configuration = this.get("resourceRegistry")?.call(
            "get",
            &[&match resource.call("getAlias", &[])? {
                Value::Null => "".into(),
                value => value,
            }],
        )?;
        let operations = match resource.call("getOperations", &[])? {
            Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
            value => value,
        };
        for (_, mut operation) in operations.pairs()? {
            if !operation.is_a(r"Sylius\Resource\Metadata\FactoryAwareOperationInterface") {
                continue;
            }
            let key = operation.call("getName", &[])?;
            operation = this.call(
                "addDefaults",
                &[&resource_configuration, &resource, &operation],
            )?;
            operations.call("add", &[&key, &operation])?;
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
    let resource_configuration = &args[0];
    let mut operation = args[2].clone();
    if operation.call("getFactory", &[])?.is_null()
        && php::str_starts_with(&[
            &match resource_configuration.call("getDriver", &[])? {
                value if value.is_truthy() => value,
                _ => "".into(),
            },
            &Value::from("doctrine"),
        ])?
        .is_truthy()
    {
        operation = operation.call(
            "withFactory",
            &[&resource_configuration.call("getServiceId", &[&Value::from("factory")])?],
        )?;
    }
    if operation.call("getFactoryMethod", &[])?.is_null() {
        operation = operation.call("withFactoryMethod", &[&Value::from("createNew")])?;
    }
    Ok(operation)
}
