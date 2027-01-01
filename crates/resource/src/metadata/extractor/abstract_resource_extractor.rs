//! `AbstractResourceExtractor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Extractor/AbstractResourceExtractor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Extractor\AbstractResourceExtractor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Sylius\Resource\Metadata\Extractor\ResourceExtractorInterface"])
        .import(&[r"Psr\Container\ContainerInterface"])
        .property("protected ?array $resources = null")
        .property("private array $collectedParameters = []")
        .property("protected array $paths")
        .property("private readonly ?ContainerInterface $container")
        .method(
            "__construct(array $paths, ?ContainerInterface $container = null)",
            constructor,
        )
        .method("getResources(): array", get_resources)
        .method("protected extractFromPath(string $path): void", |_, _| {
            Err(php::abstract_method(
                r"Sylius\Resource\Metadata\Extractor\AbstractResourceExtractor",
                "extractFromPath",
            ))
        })
        .method("protected resolve(mixed $value): mixed", resolve)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paths", args[0].clone())?;
    this.set("container", args[1].clone())?;
    Ok(Value::Null)
}

/// `getResources()`.
fn get_resources(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("resources")?.is_null() {
        return this.get("resources");
    }
    this.set("resources", Value::from(PhpArray::new()))?;
    for (_, path) in this.get("paths")?.pairs()? {
        this.call("extractFromPath", &[&path])?;
    }
    this.get("resources")
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let mut value = args[0].clone();
    if this.get("container")?.is_null() {
        return Ok(value);
    }
    if php::is_array(&[&value])?.is_truthy() {
        for (key, val) in value.pairs()? {
            php::assign(
                &mut value,
                &[Some(key.clone())],
                this.call("resolve", &[&val])?,
            )?;
        }
        return Ok(value);
    }
    if !php::is_string(&[&value])?.is_truthy() {
        return Ok(value);
    }
    let escaped_value = php::preg_replace_callback(&[
        &Value::from(r"/%%|%([^%\s]++)%/"),
        &{
            let this = this.clone();
            let value = value.clone();
            php::closure(move |args| {
                let this = &this;
                let match_ = &args[0];
                let resolved;
                let parameter = match_.item(&Value::from(1))?;
                if parameter.is_null() {
                    return Ok("%%".into());
                }
                if php::preg_match(&[&Value::from(r"/^env\(\w+\)$/"), &parameter])?.is_truthy() {
                    return Err(php::exception(
                        r"Sylius\Resource\Exception\RuntimeException",
                        &[&php::sprintf(&[
                            &Value::from(
                                "Using \"%%%s%%\" is not allowed in routing configuration.",
                            ),
                            &parameter,
                        ])?],
                    )?);
                }
                if php::array_key_exists(&[&parameter, &this.get("collectedParameters")?])?
                    .is_truthy()
                {
                    return this.get("collectedParameters")?.item(&parameter);
                }
                if this
                    .get("container")?
                    .is_a(r"Symfony\Component\DependencyInjection\ContainerInterface")
                {
                    resolved = this.get("container")?.call("getParameter", &[&parameter])?;
                } else {
                    resolved = match this.get("container")? {
                        Value::Null => Value::Null,
                        object => object.call("get", &[&parameter])?,
                    };
                }
                if php::is_string(&[&resolved])?.is_truthy()
                    || php::is_numeric(&[&resolved])?.is_truthy()
                {
                    this.assign_item(
                        "collectedParameters",
                        &[Some(parameter.clone())],
                        resolved.clone(),
                    )?;
                    return php::strval(&resolved);
                }
                Err(php::exception(
                    r"Sylius\Resource\Exception\RuntimeException",
                    &[&php::sprintf(&[
                        &Value::from(
                            "The container parameter \"%s\", used in the resource configuration value \
                 \"%s\", must be a string or numeric, but it is of type %s.",
                        ),
                        &parameter,
                        &value,
                        &php::gettype(&[&resolved])?,
                    ])?],
                )?)
            })
        },
        &value,
    ])?;
    php::str_replace(&[
        &Value::from("%%"),
        &Value::from("%"),
        &match escaped_value.clone() {
            Value::Null => "".into(),
            value => value,
        },
    ])
}
