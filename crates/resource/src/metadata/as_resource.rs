//! `AsResource`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/AsResource.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\AsResource";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?string $alias")
        .property("private ?string $section")
        .property("private ?string $formType")
        .property("private ?string $templatesDir")
        .property("private ?string $routePrefix")
        .property("private ?string $routeCondition")
        .property("private ?string $name")
        .property("private ?string $pluralName")
        .property("private ?string $applicationName")
        .property("private ?string $identifier")
        .property("private ?array $normalizationContext")
        .property("private ?array $denormalizationContext")
        .property("private ?array $validationContext")
        .property("private ?string $class")
        .property("private string|false|null $driver")
        .property("private ?array $vars")
        .property("private ?array $operations")
        .method(
            "__construct(\
                 ?string $alias = null, ?string $section = null, ?string $formType = null, \
                 ?string $templatesDir = null, ?string $routePrefix = null, ?string \
                 $routeCondition = null, ?string $name = null, ?string $pluralName = null, \
                 ?string $applicationName = null, ?string $identifier = null, ?array \
                 $normalizationContext = null, ?array $denormalizationContext = null, ?array \
                 $validationContext = null, ?string $class = null, string|false|null $driver = \
                 null, ?array $vars = null, ?array $operations = null)",
            constructor,
        )
        .method("toMetadata(): ResourceMetadata", to_metadata)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("alias", args[0].clone())?;
    this.set("section", args[1].clone())?;
    this.set("formType", args[2].clone())?;
    this.set("templatesDir", args[3].clone())?;
    this.set("routePrefix", args[4].clone())?;
    this.set("routeCondition", args[5].clone())?;
    this.set("name", args[6].clone())?;
    this.set("pluralName", args[7].clone())?;
    this.set("applicationName", args[8].clone())?;
    this.set("identifier", args[9].clone())?;
    this.set("normalizationContext", args[10].clone())?;
    this.set("denormalizationContext", args[11].clone())?;
    this.set("validationContext", args[12].clone())?;
    this.set("class", args[13].clone())?;
    this.set("driver", args[14].clone())?;
    this.set("vars", args[15].clone())?;
    this.set("operations", args[16].clone())?;
    Ok(Value::Null)
}

/// `toMetadata()`.
fn to_metadata(this: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Sylius\Resource\Metadata\ResourceMetadata",
        &[
            &this.get("alias")?,
            &this.get("section")?,
            &this.get("formType")?,
            &this.get("templatesDir")?,
            &this.get("routePrefix")?,
            &this.get("routeCondition")?,
            &this.get("name")?,
            &this.get("pluralName")?,
            &this.get("applicationName")?,
            &this.get("identifier")?,
            &this.get("normalizationContext")?,
            &this.get("denormalizationContext")?,
            &this.get("validationContext")?,
            &this.get("class")?,
            &this.get("driver")?,
            &this.get("vars")?,
            &this.get("operations")?,
        ],
    )
}
