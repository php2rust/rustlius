//! `TwigFieldType`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/FieldTypes/TwigFieldType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\FieldTypes\TwigFieldType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\FieldTypes\FieldTypeInterface"])
        .import(&[
            r"Sylius\Component\Grid\DataExtractor\DataExtractorInterface",
            r"Sylius\Component\Grid\Definition\Field",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
            r"Twig\Environment",
        ])
        .property("private DataExtractorInterface $dataExtractor")
        .property("private Environment $twig")
        .method(
            "__construct(DataExtractorInterface $dataExtractor, Environment $twig)",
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
    let data_extractor = &args[0];
    let twig = &args[1];
    this.set("dataExtractor", data_extractor.clone())?;
    this.set("twig", twig.clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let mut data = args[1].clone();
    let options = &args[2];
    if !same(&Value::from("."), &field.call("getPath", &[])?) {
        data = this.get("dataExtractor")?.call("get", &[field, &data])?;
    }
    let template = options.item(&Value::from("template"))?;
    this.get("twig")?.call(
        "render",
        &[
            &template,
            &Value::from(php_array!["data" => data.clone(), "options" => options.clone()]),
        ],
    )
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setRequired", &[&Value::from("template")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("template"), &Value::from("string")],
    )?;
    resolver.call("setDefined", &[&Value::from("vars")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("vars"), &Value::from("array")],
    )?;
    Ok(Value::Null)
}
