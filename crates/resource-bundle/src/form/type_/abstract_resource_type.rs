//! `AbstractResourceType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/AbstractResourceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .property("protected string $dataClass")
        .property("protected array $validationGroups = []")
        .method(
            "__construct(string $dataClass, array $validationGroups = [])",
            constructor,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data_class = &args[0];
    let validation_groups = &args[1];
    this.set("dataClass", data_class.clone())?;
    this.set("validationGroups", validation_groups.clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["data_class" => this.get("dataClass")?, "validation_groups" => this.get("validationGroups")?])])?;
    Ok(Value::Null)
}
