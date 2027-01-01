//! `AttributesResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/AttributesResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\AttributesResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .uses(crate::metadata::resource::factory::operation_defaults::operation_defaults)
        .import(&[
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
            r"Sylius\Resource\Symfony\Routing\Factory\RouteName\OperationRouteNameFactoryInterface",
        ])
        .property("private readonly RegistryInterface $resourceRegistry")
        .property("private readonly OperationRouteNameFactoryInterface $operationRouteNameFactory")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, OperationRouteNameFactoryInterface \
                 $operationRouteNameFactory)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private buildResourceOperations(array $attributes, string $resourceClass): array",
            build_resource_operations,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("operationRouteNameFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_metadata_collection = construct(
        r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        &[],
    )?;
    let attributes = call_static(
        r"Sylius\Resource\Reflection\ClassReflection",
        "getClassAttributes",
        &[resource_class],
    )?;
    for (_, resource) in this
        .call("buildResourceOperations", &[&attributes, resource_class])?
        .pairs()?
    {
        php::assign(&mut resource_metadata_collection, &[None], resource.clone())?;
    }
    Ok(resource_metadata_collection)
}

/// `buildResourceOperations()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn build_resource_operations(this: &Value, args: &[Value]) -> Outcome {
    let attributes = &args[0];
    let resource_class = &args[1];
    let mut resource = Value::Null;
    let mut resource_configuration = Value::Null;
    let mut operations;
    let mut key;
    let mut operation;
    let mut resources = Value::from(PhpArray::new());
    let mut index = Value::from(-1);
    for (_, attribute) in attributes.pairs()? {
        if php::is_a(&[
            &attribute.call("getName", &[])?,
            &Value::from(r"Sylius\Resource\Metadata\AsResource"),
            &Value::from(true),
        ])?
        .is_truthy()
        {
            let resource_attribute = attribute.call("newInstance", &[])?;
            resource = resource_attribute.call("toMetadata", &[])?;
            let resource_alias = resource.call("getAlias", &[])?;
            if resource_alias.is_null() {
                resource_configuration = this
                    .get("resourceRegistry")?
                    .call("getByClass", &[resource_class])?;
            } else {
                resource_configuration = this.get("resourceRegistry")?.call(
                    "get",
                    &[&match resource.call("getAlias", &[])? {
                        Value::Null => "".into(),
                        value => value,
                    }],
                )?;
            }
            resource = this.call(
                "getResourceWithDefaults",
                &[resource_class, &resource, &resource_configuration],
            )?;
            php::assign(
                &mut resources,
                &[Some({
                    index = ops::add(&index, &Value::from(1))?;
                    index.clone()
                })],
                resource.clone(),
            )?;
            operations = Value::from(PhpArray::new());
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
                        &resources.item(&index)?,
                        &this.get("operationRouteNameFactory")?,
                        &this.get("resourceRegistry")?,
                    ],
                )?;
                key = list.item(&Value::from(0))?;
                operation = list.item(&Value::from(1))?;
                php::assign(&mut operations, &[Some(key.clone())], operation.clone())?;
            }
            if operations.is_truthy() {
                {
                    let value = resources.item(&index)?.call(
                        "withOperations",
                        &[&construct(
                            r"Sylius\Resource\Metadata\Operations",
                            &[&operations],
                        )?],
                    )?;
                    php::assign(&mut resources, &[Some(index.clone())], value)?;
                }
            }
            continue;
        }
        if (resources.item(&index)?).is_null() {
            match php::attempt(|| {
                resource_configuration = this
                    .get("resourceRegistry")?
                    .call("getByClass", &[resource_class])?;
                resource = construct(
                    r"Sylius\Resource\Metadata\ResourceMetadata",
                    &[&resource_configuration.call("getAlias", &[])?],
                )?;
                resource = this.call(
                    "getResourceWithDefaults",
                    &[resource_class, &resource, &resource_configuration],
                )?;
                php::assign(
                    &mut resources,
                    &[Some({
                        index = ops::add(&index, &Value::from(1))?;
                        index.clone()
                    })],
                    resource.clone(),
                )?;
                Ok(())
            }) {
                Ok(()) => {}
                Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {}
                Err(thrown) => return Err(thrown),
            }
        }
        if !php::is_subclass_of(&[
            &attribute.call("getName", &[])?,
            &Value::from(r"Sylius\Resource\Metadata\Operation"),
        ])?
        .is_truthy()
        {
            continue;
        }
        let operation_attribute = attribute.call("newInstance", &[])?;
        let list = this.call(
            "getOperationWithDefaults",
            &[
                &operation_attribute,
                &resources.item(&index)?,
                &this.get("operationRouteNameFactory")?,
                &this.get("resourceRegistry")?,
            ],
        )?;
        key = list.item(&Value::from(0))?;
        operation = list.item(&Value::from(1))?;
        operations = match resources.item(&index)?.call("getOperations", &[])? {
            Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
            value => value,
        };
        {
            let value = resources
                .item(&index)?
                .call("withOperations", &[&operations])?;
            php::assign(&mut resources, &[Some(index.clone())], value)?;
        }
        {
            let value = resources.item(&index)?.call(
                "withOperations",
                &[&operations.call("add", &[&key, &operation])?],
            )?;
            php::assign(&mut resources, &[Some(index.clone())], value)?;
        }
    }
    Ok(resources)
}
