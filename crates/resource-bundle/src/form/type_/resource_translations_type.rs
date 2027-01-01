//! `ResourceTranslationsType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/ResourceTranslationsType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private array $definedLocalesCodes")
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(TranslationLocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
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

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call(
        "addEventListener",
        &[
            &Value::from("form.submit"),
            &php::closure(move |args| {
                let event = &args[0];
                let mut translations = event.call("getData", &[])?;
                let parent_form = event.call("getForm", &[])?.call("getParent", &[])?;
                assert::not_null(&[&parent_form])?;
                let translatable = parent_form.call("getData", &[])?;
                for (locale_code, translation) in translations.pairs()? {
                    if translation.is_null() {
                        php::unset(&mut translations, &locale_code)?;
                        continue;
                    }
                    translation.call("setLocale", &[&locale_code])?;
                    translation.call("setTranslatable", &[&translatable])?;
                }
                event.call("setData", &[&translations])?;
                Ok(Value::Null)
            }),
        ],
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
    Ok("sylius_translations".into())
}
