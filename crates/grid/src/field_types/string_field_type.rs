//! `StringFieldType`.
//!
//! Upstream: sylius/grid-bundle/src/Component/FieldTypes/StringFieldType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\FieldTypes\StringFieldType";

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
        .setter(
            "__construct(DataExtractorInterface $dataExtractor)",
            "dataExtractor",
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

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let data = &args[1];
    let value = this.get("dataExtractor")?.call("get", &[field, data])?;
    php::htmlspecialchars(&[&php::strval(&value)?])
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefined", &[&Value::from("vars")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("vars"), &Value::from("array")],
    )?;
    Ok(Value::Null)
}
