//! `AttributeTypeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator/Constraints/AttributeTypeValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AttributeBundle\Validator\Constraints\AttributeTypeValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ServiceRegistryInterface $attributeTypeRegistry")
        .method(
            "__construct(ServiceRegistryInterface $attributeTypeRegistry)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeTypeRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Attribute\Model\AttributeInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\AttributeBundle\Validator\Constraints\AttributeType"),
    ])?;
    let type_ = value.call("getType", &[])?;
    if type_.is_null()
        || this
            .get("attributeTypeRegistry")?
            .call("has", &[&type_])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("context")?.call("buildViolation", &[&constraint.get("unregisteredAttributeTypeMessage")?, &Value::from(php_array!["%type%" => type_.clone(), "%available_types%" => php::implode(&[&Value::from(", "), &php::array_keys(&[&this.get("attributeTypeRegistry")?.call("all", &[])?])?])?])])?.call("atPath", &[&Value::from("type")])?.call("addViolation", &[])?;
    Ok(Value::Null)
}
