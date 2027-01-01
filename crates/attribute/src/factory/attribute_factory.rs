//! `AttributeFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/Factory/AttributeFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Attribute\Factory\AttributeFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Attribute\Factory\AttributeFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Attribute\Model\AttributeInterface",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .property("private ServiceRegistryInterface $attributeTypesRegistry")
        .method(
            "__construct(\
                 FactoryInterface $factory, ServiceRegistryInterface $attributeTypesRegistry)",
            constructor,
        )
        .method("createNew(): AttributeInterface", create_new)
        .method(
            "createTyped(string $type): AttributeInterface",
            create_typed,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("attributeTypesRegistry", args[1].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createTyped()`.
fn create_typed(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let attribute_type = this.get("attributeTypesRegistry")?.call("get", &[type_])?;
    let attribute = this.get("factory")?.call("createNew", &[])?;
    attribute.call("setType", &[type_])?;
    attribute.call(
        "setStorageType",
        &[&attribute_type.call("getStorageType", &[])?],
    )?;
    Ok(attribute)
}
