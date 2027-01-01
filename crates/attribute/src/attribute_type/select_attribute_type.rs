//! `SelectAttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/AttributeType/SelectAttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Attribute\AttributeType\SelectAttributeType";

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
                 ExecutionContextInterface $context, ?array $value, array \
                 $validationConfiguration): ConstraintViolationListInterface",
            get_validation_errors,
        )
        .register();
}

/// `getStorageType()`.
fn get_storage_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("json".into())
}

/// `getType()`.
fn get_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("select".into())
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let attribute_value = &args[0];
    let context = &args[1];
    let configuration = &args[2];
    if !configuration.has_item(&Value::from("required"))?
        && !configuration.has_item(&Value::from("multiple"))?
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
fn get_validation_errors(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let value = &args[1];
    let validation_configuration = &args[2];
    let validator = context.call("getValidator", &[])?;
    let mut constraints = Value::from(php_array![construct(
        r"Symfony\Component\Validator\Constraints\All",
        &[&Value::from(php_array![construct(
            r"Symfony\Component\Validator\Constraints\Type",
            &[&Value::from("string")]
        )?])]
    )?]);
    if validation_configuration.has_item(&Value::from("required"))? {
        php::assign(
            &mut constraints,
            &[None],
            construct(r"Symfony\Component\Validator\Constraints\NotBlank", &[])?,
        )?;
    }
    if validation_configuration.has_item(&Value::from("min"))?
        && validation_configuration
            .item(&Value::from("min"))?
            .is_truthy()
    {
        php::assign(
            &mut constraints,
            &[None],
            construct(
                r"Symfony\Component\Validator\Constraints\Count",
                &[
                    &Value::Null,
                    &php::intval(&validation_configuration.item(&Value::from("min"))?),
                ],
            )?,
        )?;
    }
    if validation_configuration.has_item(&Value::from("max"))?
        && validation_configuration
            .item(&Value::from("max"))?
            .is_truthy()
    {
        php::assign(
            &mut constraints,
            &[None],
            construct(
                r"Symfony\Component\Validator\Constraints\Count",
                &[
                    &Value::Null,
                    &Value::Null,
                    &php::intval(&validation_configuration.item(&Value::from("max"))?),
                ],
            )?,
        )?;
    }
    validator.call("validate", &[value, &constraints])
}
