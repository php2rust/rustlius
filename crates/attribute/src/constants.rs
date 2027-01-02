//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Attribute\AttributeType\CheckboxAttributeType",
        &[],
        &[("TYPE", Value::from("checkbox"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\DateAttributeType",
        &[],
        &[("TYPE", Value::from("date"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\DatetimeAttributeType",
        &[],
        &[("TYPE", Value::from("datetime"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\FloatAttributeType",
        &[],
        &[("TYPE", Value::from("float"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\IntegerAttributeType",
        &[],
        &[("TYPE", Value::from("integer"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\PercentAttributeType",
        &[],
        &[("TYPE", Value::from("percent"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\SelectAttributeType",
        &[],
        &[("TYPE", Value::from("select"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\TextAttributeType",
        &[],
        &[("TYPE", Value::from("text"))],
    );
    constants(
        r"Sylius\Component\Attribute\AttributeType\TextareaAttributeType",
        &[],
        &[("TYPE", Value::from("textarea"))],
    );
    constants(
        r"Sylius\Component\Attribute\Model\AttributeValueInterface",
        &[],
        &[
            ("STORAGE_BOOLEAN", Value::from("boolean")),
            ("STORAGE_DATE", Value::from("date")),
            ("STORAGE_DATETIME", Value::from("datetime")),
            ("STORAGE_FLOAT", Value::from("float")),
            ("STORAGE_INTEGER", Value::from("integer")),
            ("STORAGE_JSON", Value::from("json")),
            ("STORAGE_TEXT", Value::from("text")),
        ],
    );
    constants(
        r"Sylius\Component\Attribute\Repository\AttributeRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Attribute\Repository\AttributeTranslationRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Attribute\Repository\AttributeValueRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
