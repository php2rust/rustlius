//! `EventShortNameResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/EventShortNameResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\EventShortNameResourceMetadataCollectionFactory";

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
    if operation.call("getEventShortName", &[])?.is_null() {
        let mut short_name =
            if operation.is_a(r"Sylius\Resource\Metadata\ApplyStateMachineTransition") {
                "update".into()
            } else {
                match operation.call("getShortName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                }
            };
        let bulk_prefix = "bulk_".into();
        if php::str_starts_with(&[&short_name, &bulk_prefix])?.is_truthy() {
            short_name = php::substr(&[&short_name, &php::strlen(&[&bulk_prefix])?])?;
        }
        operation = operation.call("withEventShortName", &[&short_name])?;
    }
    Ok(operation)
}
