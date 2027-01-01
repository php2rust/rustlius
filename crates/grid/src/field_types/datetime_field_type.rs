//! `DatetimeFieldType`.
//!
//! Upstream: sylius/grid-bundle/src/Component/FieldTypes/DatetimeFieldType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\FieldTypes\DatetimeFieldType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\FieldTypes\FieldTypeInterface"])
        .import(&[
            r"Sylius\Component\Grid\DataExtractor\DataExtractorInterface",
            r"Sylius\Component\Grid\Definition\Field",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private DataExtractorInterface $dataExtractor")
        .property("private ?string $timezone")
        .method(
            "__construct(DataExtractorInterface $dataExtractor, ?string $timezone = null)",
            constructor,
        )
        .method(
            "render(Field $field, mixed $data, array $options): string",
            render,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("timezone", args[1].clone())?;
    let data_extractor = &args[0];
    this.set("dataExtractor", data_extractor.clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let data = &args[1];
    let options = &args[2];
    let mut value = this.get("dataExtractor")?.call("get", &[field, data])?;
    if value.is_null() {
        return Ok("".into());
    }
    assert::is_instance_of(&[&value, &Value::from("DateTimeInterface")])?;
    if !options.item(&Value::from("timezone"))?.is_null() {
        let timezone = options.item(&Value::from("timezone"))?;
        value = value.call("setTimezone", &[&construct("DateTimeZone", &[&timezone])?])?;
    }
    let format = options.item(&Value::from("format"))?;
    value.call("format", &[&format])
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefault",
        &[&Value::from("format"), &Value::from("Y-m-d H:i:s")],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("format"), &Value::from("string")],
    )?;
    resolver.call(
        "setDefault",
        &[&Value::from("timezone"), &this.get("timezone")?],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("timezone"),
            &Value::from(php_array!["null", "string"]),
        ],
    )?;
    resolver.call("setDefined", &[&Value::from("vars")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("vars"), &Value::from("array")],
    )?;
    Ok(Value::Null)
}
