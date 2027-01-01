//! `AttributeValue`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/Model/AttributeValue.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Attribute\Model\AttributeValue";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Attribute\Model\AttributeValueInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&["DateTimeInterface"])
        .property("protected $id")
        .property("protected $subject")
        .property("protected $attribute")
        .property("protected $localeCode")
        .property("private $text")
        .property("private $boolean")
        .property("private $integer")
        .property("private $float")
        .property("private $datetime")
        .property("private $date")
        .property("private $json")
        .getter("getId()", "id")
        .getter("getSubject(): ?AttributeSubjectInterface", "subject")
        .setter(
            "setSubject(?AttributeSubjectInterface $subject): void",
            "subject",
        )
        .getter("getAttribute(): ?AttributeInterface", "attribute")
        .setter(
            "setAttribute(?AttributeInterface $attribute): void",
            "attribute",
        )
        .getter("getLocaleCode(): ?string", "localeCode")
        .setter("setLocaleCode(?string $localeCode): void", "localeCode")
        .method("getValue(): mixed", get_value)
        .method("setValue(mixed $value): void", set_value)
        .method("getCode(): ?string", get_code)
        .method("getName(): ?string", get_name)
        .method("getType(): ?string", get_type)
        .getter("protected getBoolean(): ?bool", "boolean")
        .setter("protected setBoolean(?bool $boolean): void", "boolean")
        .getter("protected getText(): ?string", "text")
        .setter("protected setText(?string $text): void", "text")
        .getter("protected getInteger(): ?int", "integer")
        .setter("protected setInteger(?int $integer): void", "integer")
        .getter("protected getFloat(): ?float", "float")
        .setter("protected setFloat(?float $float): void", "float")
        .getter("protected getDatetime(): ?DateTimeInterface", "datetime")
        .setter(
            "protected setDatetime(?DateTimeInterface $datetime): void",
            "datetime",
        )
        .getter("protected getDate(): ?DateTimeInterface", "date")
        .setter("protected setDate(?DateTimeInterface $date): void", "date")
        .getter("protected getJson(): ?array", "json")
        .setter("protected setJson(?array $json): void", "json")
        .method(
            "protected assertAttributeIsSet(): void",
            assert_attribute_is_set,
        )
        .register();
}

/// `getValue()`.
fn get_value(this: &Value, _: &[Value]) -> Outcome {
    if this.get("attribute")?.is_null() {
        return Ok(Value::Null);
    }
    let getter = php::concat(&[
        &Value::from("get"),
        &this.get("attribute")?.call("getStorageType", &[])?,
    ])?;
    this.call(&getter.text()?, &[])
}

/// `setValue()`.
fn set_value(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.call("assertAttributeIsSet", &[])?;
    let setter = php::concat(&[
        &Value::from("set"),
        &this.get("attribute")?.call("getStorageType", &[])?,
    ])?;
    this.call(&setter.text()?, &[value])?;
    Ok(Value::Null)
}

/// `getCode()`.
fn get_code(this: &Value, _: &[Value]) -> Outcome {
    this.call("assertAttributeIsSet", &[])?;
    this.get("attribute")?.call("getCode", &[])
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    this.call("assertAttributeIsSet", &[])?;
    this.get("attribute")?.call("getName", &[])
}

/// `getType()`.
fn get_type(this: &Value, _: &[Value]) -> Outcome {
    this.call("assertAttributeIsSet", &[])?;
    this.get("attribute")?.call("getType", &[])
}

/// `assertAttributeIsSet()`.
fn assert_attribute_is_set(this: &Value, _: &[Value]) -> Outcome {
    if this.get("attribute")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The attribute is undefined, so you cannot access proxy methods.",
            )],
        )?);
    }
    Ok(Value::Null)
}
