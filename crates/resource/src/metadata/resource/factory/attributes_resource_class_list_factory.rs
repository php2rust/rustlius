//! `AttributesResourceClassListFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/AttributesResourceClassListFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\AttributesResourceClassListFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceClassListFactoryInterface",
        ])
        .import(&[r"Sylius\Resource\Metadata\Resource\ResourceClassList"])
        .property("private readonly array $mapping")
        .property("private readonly ?ResourceClassListFactoryInterface $decorated")
        .method(
            "__construct(array $mapping, ?ResourceClassListFactoryInterface $decorated = null)",
            constructor,
        )
        .method("create(): ResourceClassList", create)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("mapping", args[0].clone())?;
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
    let paths = match this.get("mapping")?.item(&Value::from("paths"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    for (_, reflection_class) in call_static(
        r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator",
        "getReflectionClassesFromDirectories",
        &[&paths],
    )?
    .pairs()?
    {
        resource_class = reflection_class.call("getName", &[])?;
        if same(
            &Value::from(PhpArray::new()),
            &call_static(
                r"Sylius\Resource\Reflection\ClassReflection",
                "getClassAttributes",
                &[
                    &resource_class,
                    &Value::from(r"Sylius\Resource\Metadata\AsResource"),
                ],
            )?,
        ) {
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
