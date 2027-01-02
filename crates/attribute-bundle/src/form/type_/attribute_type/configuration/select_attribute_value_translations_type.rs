//! `SelectAttributeValueTranslationsType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType/Configuration/SelectAttributeValueTranslationsType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeValueTranslationsType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private array $definedLocalesCodes")
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(TranslationLocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let locale_provider = &args[0];
    this.set(
        "definedLocalesCodes",
        locale_provider.call("getDefinedLocalesCodes", &[])?,
    )?;
    this.set(
        "defaultLocaleCode",
        locale_provider.call("getDefaultLocaleCode", &[])?,
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["entries" => this.get("definedLocalesCodes")?, "entry_name" => php::closure(move |args| { let locale_code = &args[0];
Ok(locale_code.clone())
 }), "entry_options" => { let this = this.clone(); php::closure(move |args| { let this = &this; let locale_code = &args[0];
Ok(Value::from(php_array!["required" => same(locale_code, &this.get("defaultLocaleCode")?)]))
 }) }])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ResourceBundle\Form\Type\FixedCollectionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_select_attribute_value_translations".into())
}
