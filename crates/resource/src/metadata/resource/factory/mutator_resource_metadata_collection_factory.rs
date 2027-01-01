//! `MutatorResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/MutatorResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\MutatorResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\Mutator\OperationMutatorCollectionInterface",
            r"Sylius\Resource\Metadata\Mutator\ResourceMutatorCollectionInterface",
            r"Sylius\Resource\Metadata\Operations",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private readonly ResourceMutatorCollectionInterface $resourceMutators")
        .property("private readonly OperationMutatorCollectionInterface $operationMutators")
        .property("private readonly ?ResourceMetadataCollectionFactoryInterface $decorated")
        .method(
            "__construct(\
                 ResourceMutatorCollectionInterface $resourceMutators, \
                 OperationMutatorCollectionInterface $operationMutators, \
                 ?ResourceMetadataCollectionFactoryInterface $decorated = null)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private mutateResource(\
                 ResourceMetadata $resource, string $resourceClass): ResourceMetadata",
            mutate_resource,
        )
        .method(
            "private mutateOperations(Operations $operations): Operations",
            mutate_operations,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceMutators", args[0].clone())?;
    this.set("operationMutators", args[1].clone())?;
    this.set("decorated", args[2].clone())?;
    Ok(Value::Null)
}

/// `create()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_metadata_collection = construct(
        r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        &[],
    )?;
    if this.get("decorated")?.is_truthy() {
        resource_metadata_collection = this.get("decorated")?.call("create", &[resource_class])?;
    }
    let mut new_metadata_collection = construct(
        r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        &[],
    )?;
    for (_, mut resource) in resource_metadata_collection.pairs()? {
        resource = this.call("mutateResource", &[&resource, resource_class])?;
        let operations = this.call(
            "mutateOperations",
            &[&match resource.call("getOperations", &[])? {
                Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
                value => value,
            }],
        )?;
        resource = resource.call("withOperations", &[&operations])?;
        php::assign(&mut new_metadata_collection, &[None], resource.clone())?;
    }
    Ok(new_metadata_collection)
}

/// `mutateResource()`.
fn mutate_resource(this: &Value, args: &[Value]) -> Outcome {
    let mut resource = args[0].clone();
    let resource_class = &args[1];
    for (_, mutator) in this
        .get("resourceMutators")?
        .call("get", &[resource_class])?
        .pairs()?
    {
        resource = mutator.run(&[&resource])?;
    }
    Ok(resource)
}

/// `mutateOperations()`.
fn mutate_operations(this: &Value, args: &[Value]) -> Outcome {
    let operations = &args[0];
    let new_operations = construct(r"Sylius\Resource\Metadata\Operations", &[])?;
    for (key, mut operation) in operations.pairs()? {
        for (_, mutator) in this
            .get("operationMutators")?
            .call("get", &[&key])?
            .pairs()?
        {
            operation = mutator.run(&[&operation])?;
        }
        new_operations.call("add", &[&key, &operation])?;
    }
    Ok(new_operations)
}
