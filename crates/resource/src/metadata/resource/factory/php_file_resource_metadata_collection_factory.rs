//! `PhpFileResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/PhpFileResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\PhpFileResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .uses(crate::metadata::resource::factory::operation_defaults::operation_defaults)
        .import(&[
            r"Sylius\Resource\Metadata\Extractor\ResourceExtractorInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
            r"Sylius\Resource\Symfony\Routing\Factory\RouteName\OperationRouteNameFactoryInterface",
        ])
        .property("private readonly RegistryInterface $resourceRegistry")
        .property("private readonly OperationRouteNameFactoryInterface $operationRouteNameFactory")
        .property("private readonly ResourceExtractorInterface $phpfileResourceMetadataExtractor")
        .property("private readonly ?ResourceMetadataCollectionFactoryInterface $decorated")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, OperationRouteNameFactoryInterface \
                 $operationRouteNameFactory, ResourceExtractorInterface \
                 $phpfileResourceMetadataExtractor, ?ResourceMetadataCollectionFactoryInterface \
                 $decorated = null)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("operationRouteNameFactory", args[1].clone())?;
    this.set("phpfileResourceMetadataExtractor", args[2].clone())?;
    this.set("decorated", args[3].clone())?;
    Ok(Value::Null)
}

/// `create()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_configuration;
    let mut resource_metadata_collection = construct(
        r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        &[],
    )?;
    if this.get("decorated")?.is_truthy() {
        resource_metadata_collection = this.get("decorated")?.call("create", &[resource_class])?;
    }
    for (_, mut resource) in this
        .get("phpfileResourceMetadataExtractor")?
        .call("getResources", &[])?
        .pairs()?
    {
        if !same(resource_class, &resource.call("getClass", &[])?) {
            continue;
        }
        let resource_alias = resource.call("getAlias", &[])?;
        if resource_alias.is_null() {
            resource_configuration = this
                .get("resourceRegistry")?
                .call("getByClass", &[resource_class])?;
        } else {
            resource_configuration = this
                .get("resourceRegistry")?
                .call("get", &[&resource_alias])?;
        }
        resource = this.call(
            "getResourceWithDefaults",
            &[resource_class, &resource, &resource_configuration],
        )?;
        let mut operations = Value::from(PhpArray::new());
        for (_, mut operation) in (match resource.call("getOperations", &[])? {
            Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
            value => value,
        })
        .pairs()?
        {
            let list = this.call(
                "getOperationWithDefaults",
                &[
                    &operation,
                    &resource,
                    &this.get("operationRouteNameFactory")?,
                    &this.get("resourceRegistry")?,
                ],
            )?;
            let key = list.item(&Value::from(0))?;
            operation = list.item(&Value::from(1))?;
            php::assign(&mut operations, &[Some(key.clone())], operation.clone())?;
        }
        if operations.is_truthy() {
            resource = resource.call(
                "withOperations",
                &[&construct(
                    r"Sylius\Resource\Metadata\Operations",
                    &[&operations],
                )?],
            )?;
        }
        php::assign(&mut resource_metadata_collection, &[None], resource.clone())?;
    }
    Ok(resource_metadata_collection)
}
