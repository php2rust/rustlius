//! `DatetimeAttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/AttributeType/DatetimeAttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Attribute\AttributeType\DatetimeAttributeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Attribute\AttributeType\AttributeTypeInterface"])
        .import(&[
            r"Sylius\Component\Attribute\Model\AttributeValueInterface",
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
        .register();
}

/// `getStorageType()`.
fn get_storage_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("datetime".into())
}

/// `getType()`.
fn get_type(_: &Value, _: &[Value]) -> Outcome {
    Ok("datetime".into())
}

/// `validate()`.
fn validate(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
