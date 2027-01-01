//! `PhpFileResourceClassListFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/PhpFileResourceClassListFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\PhpFileResourceClassListFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceClassListFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\Extractor\ResourceExtractorInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceClassList",
        ])
        .property("private readonly ResourceExtractorInterface $phpFileResourceMetadataExtractor")
        .property("private readonly ?ResourceClassListFactoryInterface $decorated")
        .method(
            "__construct(\
                 ResourceExtractorInterface $phpFileResourceMetadataExtractor, \
                 ?ResourceClassListFactoryInterface $decorated = null)",
            constructor,
        )
        .method("create(): ResourceClassList", create)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("phpFileResourceMetadataExtractor", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, _: &[Value]) -> Outcome {
    let mut resource_class;
    let mut classes = Value::from(PhpArray::new());
    if this.get("decorated")?.is_truthy() {
        for (_, resource_class) in this.get("decorated")?.call("create", &[])?.pairs()? {
            php::assign(
                &mut classes,
                &[Some(resource_class.clone())],
                Value::from(true),
            )?;
        }
    }
    for (_, resource) in this
        .get("phpFileResourceMetadataExtractor")?
        .call("getResources", &[])?
        .pairs()?
    {
        resource_class = resource.call("getClass", &[])?;
        if resource_class.is_null() {
            continue;
        }
        php::assign(
            &mut classes,
            &[Some(resource_class.clone())],
            Value::from(true),
        )?;
    }
    construct(
        r"Sylius\Resource\Metadata\Resource\ResourceClassList",
        &[&php::array_keys(&[&classes])?],
    )
}
