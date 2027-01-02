//! `LocaleToCodeTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Form/DataTransformer/LocaleToCodeTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Form\DataTransformer\LocaleToCodeTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Sylius\Component\Locale\Model\LocaleInterface",
            r"Sylius\Component\Locale\Provider\LocaleCollectionProviderInterface",
        ])
        .property("private LocaleCollectionProviderInterface $localesProvider")
        .method(
            "__construct(LocaleCollectionProviderInterface $localesProvider)",
            constructor,
        )
        .method("transform(mixed $value): ?string", transform)
        .method(
            "reverseTransform(mixed $value): ?LocaleInterface",
            reverse_transform,
        )
        .method(
            "private getLocaleByCode(string $localeCode): LocaleInterface",
            get_locale_by_code,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localesProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !value.is_a(r"Sylius\Component\Locale\Model\LocaleInterface") {
        return Ok(Value::Null);
    }
    value.call("getCode", &[])
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_string(&[value])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.call("getLocaleByCode", &[value])
}

/// `getLocaleByCode()`.
fn get_locale_by_code(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let locales = this.get("localesProvider")?.call("getAll", &[])?;
    if !locales.has_item(locale_code)? {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\TransformationFailedException",
            &[&php::sprintf(&[
                &Value::from("Locale with code \"%s\" does not exist."),
                locale_code,
            ])?],
        )?);
    }
    locales.item(locale_code)
}
