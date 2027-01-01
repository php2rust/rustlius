//! `AttributeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/AttributeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\AttributeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Registry\ServiceRegistryInterface"])
        .property("private readonly ServiceRegistryInterface $attributeTypeRegistry")
        .method(
            "__construct(ServiceRegistryInterface $attributeTypeRegistry)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeTypeRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_attribute_types"),
            &Value::from(php_array![this.get("attributeTypeRegistry")?, "all"])
        ]
    )?]))
}
