//! `PathPrefixBasedOperationResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Resolver/PathPrefixBasedOperationResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Resolver\PathPrefixBasedOperationResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Resolver\OperationResolverInterface"])
        .import(&[
            r"ApiPlatform\Metadata\Operation",
            r"ApiPlatform\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .property(
            "private ResourceMetadataCollectionFactoryInterface $resourceMetadataCollectionFactory",
        )
        .method(
            "__construct(\
                 ResourceMetadataCollectionFactoryInterface \
                 $resourceMetadataCollectionFactory)",
            constructor,
        )
        .method(
            "resolve(\
                 string $resourceClass, ?string $pathPrefix, ?Operation $operation): \
                 ?Operation",
            resolve,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceMetadataCollectionFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let path_prefix = &args[1];
    let operation = &args[2];
    if !operation.is_null()
        && !same(&operation.call("getName", &[])?, &Value::from(""))
        && !operation.is_a(r"ApiPlatform\Metadata\Patch")
        && !operation.is_a(r"ApiPlatform\Metadata\Put")
    {
        return Ok(operation.clone());
    }
    let resource_metadata_collection = this
        .get("resourceMetadataCollectionFactory")?
        .call("create", &[resource_class])?;
    for (_, resource_metadata) in resource_metadata_collection.pairs()? {
        for (operation_name, resource_operation) in
            resource_metadata.call("getOperations", &[])?.pairs()?
        {
            if !resource_operation.is_a(r"ApiPlatform\Metadata\Get")
                && !resource_operation.is_a(r"ApiPlatform\Metadata\NotExposed")
            {
                continue;
            }
            if php::str_starts_with(&[
                &operation_name,
                &php::concat(&[&Value::from("_api_/"), path_prefix])?,
            ])?
            .is_truthy()
                || php::str_starts_with(&[
                    &operation_name,
                    &php::concat(&[&Value::from("sylius_api_"), path_prefix])?,
                ])?
                .is_truthy()
            {
                return Ok(resource_operation);
            }
        }
    }
    Ok(operation.clone())
}
