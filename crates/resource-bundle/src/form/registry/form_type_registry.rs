//! `FormTypeRegistry`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Registry/FormTypeRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistryInterface"])
        .property("private array $formTypes = []")
        .method(
            "add(string $identifier, string $typeIdentifier, string $formType): void",
            add,
        )
        .method(
            "get(string $identifier, string $typeIdentifier): ?string",
            get,
        )
        .method("has(string $identifier, string $typeIdentifier): bool", has)
        .register();
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    let type_identifier = &args[1];
    let form_type = &args[2];
    this.assign_item(
        "formTypes",
        &[Some(identifier.clone()), Some(type_identifier.clone())],
        form_type.clone(),
    )?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    let type_identifier = &args[1];
    if !this
        .call("has", &[identifier, type_identifier])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("formTypes")?
        .item(identifier)?
        .item(type_identifier)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    let type_identifier = &args[1];
    Ok(Value::from(
        this.get("formTypes")?
            .item(identifier)?
            .has_item(type_identifier)?,
    ))
}
