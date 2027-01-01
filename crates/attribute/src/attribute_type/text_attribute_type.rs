//! `TextAttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/AttributeType/TextAttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Attribute\AttributeType\TextAttributeType";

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
                 ExecutionContextInterface $context, ?string $value, array \
                 $validationConfiguration): ConstraintViolationListInterface",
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
    Ok("text".into())
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let attribute_value = &args[0];
    let context = &args[1];
    let configuration = &args[2];
    if !configuration.has_item(&Value::from("required"))?
        && (!configuration.has_item(&Value::from("min"))?
            || !configuration.has_item(&Value::from("max"))?)
    {
        return Ok(Value::Null);
    }
    let value = attribute_value.call("getValue", &[])?;
    for (_, error) in this
        .call("getValidationErrors", &[context, &value, configuration])?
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
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get_validation_errors(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let value = &args[1];
    let validation_configuration = &args[2];
    let validator = context.call("getValidator", &[])?;
    let mut constraints = Value::from(PhpArray::new());
    if validation_configuration.has_item(&Value::from("required"))? {
        constraints = Value::from(php_array![construct(
            r"Symfony\Component\Validator\Constraints\NotBlank",
            &[]
        )?]);
    }
    if validation_configuration.has_item(&Value::from("min"))?
        && validation_configuration.has_item(&Value::from("max"))?
    {
        php::assign(
            &mut constraints,
            &[None],
            construct(
                r"Symfony\Component\Validator\Constraints\Length",
                &[
                    &Value::Null,
                    &php::intval(&validation_configuration.item(&Value::from("min"))?),
                    &php::intval(&validation_configuration.item(&Value::from("max"))?),
                ],
            )?,
        )?;
    }
    validator.call("validate", &[value, &constraints])
}
