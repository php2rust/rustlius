//! `TemplatesDirResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/TemplatesDirResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\TemplatesDirResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private ResourceMetadataCollectionFactoryInterface $decorated")
        .property("private array $settings")
        .method(
            "__construct(\
                 ResourceMetadataCollectionFactoryInterface $decorated, array $settings = [])",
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
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    this.set("settings", args[1].clone())?;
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
    if operation.call("getTemplate", &[])?.is_null() {
        let template_dir = match resource.call("getTemplatesDir", &[])? {
            Value::Null => match this
                .get("settings")?
                .item(&Value::from("default_templates_dir"))?
            {
                Value::Null => "".into(),
                value => value,
            },
            value => value,
        };
        let template = php::sprintf(&[
            &Value::from("%s/%s.html.twig"),
            &template_dir,
            &match operation.call("getShortName", &[])? {
                Value::Null => "".into(),
                value => value,
            },
        ])?;
        operation = operation.call("withTemplate", &[&template])?;
    }
    Ok(operation)
}
