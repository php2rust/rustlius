//! `ValidAttributeValueValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator/Constraints/ValidAttributeValueValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AttributeBundle\Validator\Constraints\ValidAttributeValueValidator";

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
    if !value.is_a(r"Sylius\Component\Attribute\Model\AttributeValueInterface") {
        return Err(resource::exception::unexpected_type(&[
            &php::class_of(value),
            &Value::from(r"Sylius\Component\Attribute\Model\AttributeValueInterface"),
        ])?);
    }
    let attribute_type = this
        .get("attributeTypeRegistry")?
        .call("get", &[&value.call("getType", &[])?])?;
    attribute_type.call(
        "validate",
        &[
            value,
            &this.get("context")?,
            &value
                .call("getAttribute", &[])?
                .call("getConfiguration", &[])?,
        ],
    )?;
    Ok(Value::Null)
}
