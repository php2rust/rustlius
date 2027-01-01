//! `EnumFieldType`.
//!
//! Upstream: sylius/grid-bundle/src/Component/FieldTypes/EnumFieldType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\FieldTypes\EnumFieldType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\FieldTypes\FieldTypeInterface"])
        .import(&[
            r"Sylius\Component\Grid\DataExtractor\DataExtractorInterface",
            r"Sylius\Component\Grid\Definition\Field",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private DataExtractorInterface $dataExtractor")
        .property("private ?TranslatorInterface $translator")
        .method(
            "__construct(\
                 DataExtractorInterface $dataExtractor, ?TranslatorInterface $translator = \
                 null)",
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
    this.set("dataExtractor", args[0].clone())?;
    this.set("translator", args[1].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let data = &args[1];
    let enum_ = this.get("dataExtractor")?.call("get", &[field, data])?;
    if enum_.is_null() {
        return Ok("".into());
    }
    assert::is_instance_of(&[&enum_, &Value::from("UnitEnum")])?;
    if enum_.is_a(r"Symfony\Contracts\Translation\TranslatableInterface") {
        if this.get("translator")?.is_null() {
            return Err(php::exception(
                r"Sylius\Component\Grid\Exception\LogicException",
                &[&Value::from(
                    "You have configured a translatable enum, but Symfony translator is not \
                 available. Try running \"composer require symfony/translator\".",
                )],
            )?);
        }
        return enum_.call("trans", &[&this.get("translator")?]);
    }
    if enum_.is_a("BackedEnum") {
        return php::strval(&enum_.get("value")?);
    }
    enum_.get("name")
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
