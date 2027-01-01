//! `TextareaAttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/AttributeType/TextareaAttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Attribute\AttributeType\TextareaAttributeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Attribute\AttributeType\AttributeTypeInterface"])
        .import(&[
            r"Sylius\Component\Attribute\Model\AttributeValueInterface",
            r"Symfony\Component\Validator\ConstraintViolationListInterface",
            r"Symfony\Component\Validator\Context\ExecutionContextInterface",
        ])
        .method("getStorageType(): string", get_storage_type)
        .method("getType(): string", get_type)
        .method(
            "validate(\
                 AttributeValueInterface $attributeValue, ExecutionContextInterface $context, \
                 array $configuration): void",
            validate,
        )
        .method(
            "private getValidationErrors(\
                 ExecutionContextInterface $context, ?string $value): \
                 ConstraintViolationListInterface",
            get_validation_errors,
        )
        .register();
}

/// `getStorageType()`.
fn get_storage_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("text".into())
}

/// `getType()`.
fn get_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("textarea".into())
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let attribute_value = &args[0];
    let context = &args[1];
    let configuration = &args[2];
    if !configuration.has_item(&Value::from("required"))? {
        return Ok(Value::Null);
    }
    let value = attribute_value.call("getValue", &[])?;
    for (_, error) in this
        .call("getValidationErrors", &[context, &value])?
        .pairs()?
    {
        context
            .call("buildViolation", &[&error.call("getMessage", &[])?])?
            .call("atPath", &[&Value::from("value")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}

/// `getValidationErrors()`.
fn get_validation_errors(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let value = &args[1];
    let validator = context.call("getValidator", &[])?;
    validator.call(
        "validate",
        &[
            value,
            &Value::from(php_array![construct(
                r"Symfony\Component\Validator\Constraints\NotBlank",
                &[]
            )?]),
        ],
    )
}
