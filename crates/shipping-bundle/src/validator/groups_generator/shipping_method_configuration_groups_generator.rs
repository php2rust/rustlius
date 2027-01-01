//! `ShippingMethodConfigurationGroupsGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/GroupsGenerator/ShippingMethodConfigurationGroupsGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Validator\GroupsGenerator\ShippingMethodConfigurationGroupsGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private array $validationGroups")
        .method("__construct(array $validationGroups)", constructor)
        .method("__invoke($object): array", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("validationGroups", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let mut object = args[0].clone();
    if object.is_a(r"Symfony\Component\Form\FormInterface") {
        object = object.call("getData", &[])?;
    }
    assert::is_instance_of(&[
        &object,
        &Value::from(r"Sylius\Component\Shipping\Model\ShippingMethodInterface"),
    ])?;
    Ok(
        match this
            .get("validationGroups")?
            .item(&object.call("getCalculator", &[])?)?
        {
            Value::Null => Value::from(php_array!["sylius"]),
            value => value,
        },
    )
}
