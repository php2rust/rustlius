//! `PluralNameResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/PluralNameResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\PluralNameResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\Inflector\InflectorInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private readonly ResourceMetadataCollectionFactoryInterface $decorated")
        .property("private readonly InflectorInterface $inflector")
        .property("private readonly bool $routingBcLayerEnabled")
        .property("private readonly ?RegistryInterface $resourceRegistry")
        .method(
            "__construct(\
                 ResourceMetadataCollectionFactoryInterface $decorated, InflectorInterface \
                 $inflector, bool $routingBcLayerEnabled = true, ?RegistryInterface \
                 $resourceRegistry = null)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private addDefaults(ResourceMetadata $resource): ResourceMetadata",
            add_defaults,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    this.set("inflector", args[1].clone())?;
    this.set("routingBcLayerEnabled", args[2].clone())?;
    this.set("resourceRegistry", args[3].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_collection_metadata =
        this.get("decorated")?.call("create", &[resource_class])?;
    for (i, resource) in resource_collection_metadata
        .call("getIterator", &[])?
        .pairs()?
    {
        php::assign(
            &mut resource_collection_metadata,
            &[Some(i.clone())],
            this.call("addDefaults", &[&resource])?,
        )?;
    }
    Ok(resource_collection_metadata)
}

/// `addDefaults()`.
fn add_defaults(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    if !resource.call("getPluralName", &[])?.is_null() {
        return Ok(resource.clone());
    }
    if this.get("routingBcLayerEnabled")?.is_truthy() {
        if this.get("resourceRegistry")?.is_null() {
            return Err(php::exception(
                r"Sylius\Resource\Exception\LogicException",
                &[&php::sprintf(&[
                    &Value::from(
                        "Routing Bc-Layer is enabled, but the resource registry is not passed as \
                 constructor arguments of \"%s\" class.",
                    ),
                    &Value::from(
                        r"Sylius\Resource\Metadata\Resource\Factory\PluralNameResourceMetadataCollectionFactory",
                    ),
                ])?],
            )?);
        }
        let resource_configuration = this.get("resourceRegistry")?.call(
            "get",
            &[&match resource.call("getAlias", &[])? {
                Value::Null => "".into(),
                value => value,
            }],
        )?;
        return resource.call(
            "withPluralName",
            &[&resource_configuration.call("getPluralName", &[])?],
        );
    }
    let resource_name = resource.call("getName", &[])?;
    resource.call(
        "withPluralName",
        &[&this
            .get("inflector")?
            .call("pluralize", &[&resource_name])?],
    )
}
