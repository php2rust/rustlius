//! `SelectAttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType/SelectAttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\SelectAttributeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(TranslationLocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method("getParent(): string", get_parent)
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let locale_provider = &args[0];
    this.set(
        "defaultLocaleCode",
        locale_provider.call("getDefaultLocaleCode", &[])?,
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if php::is_array(&[&options.item(&Value::from("configuration"))?])?.is_truthy()
        && options
            .item(&Value::from("configuration"))?
            .has_item(&Value::from("multiple"))?
        && !options
            .item(&Value::from("configuration"))?
            .item(&Value::from("multiple"))?
            .is_truthy()
    {
        builder.call(
            "addModelTransformer",
            &[&construct(
                r"Symfony\Component\Form\CallbackTransformer",
                &[
                    &php::closure(move |args| {
                        let array = &args[0];
                        if php::is_array(&[array])?.is_truthy()
                            && ops::less(&Value::from(0), &php::count(&[array])?)
                        {
                            return array.item(&Value::from(0));
                        }
                        Ok(Value::Null)
                    }),
                    &php::closure(move |args| {
                        let string = &args[0];
                        if !string.is_null() {
                            return Ok(Value::from(php_array![string.clone()]));
                        }
                        Ok(Value::from(PhpArray::new()))
                    }),
                ],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setRequired", &[&Value::from("configuration")])?
        .call(
            "setDefault",
            &[
                &Value::from("placeholder"),
                &Value::from("sylius.form.attribute_type_configuration.select.choose"),
            ],
        )?
        .call(
            "setDefault",
            &[&Value::from("locale_code"), &this.get("defaultLocaleCode")?],
        )?
        .call(
            "setNormalizer",
            &[&Value::from("choices"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let options = &args[0];
                    if php::is_array(&[&options.item(&Value::from("configuration"))?])?.is_truthy()
                        && options
                            .item(&Value::from("configuration"))?
                            .has_item(&Value::from("choices"))?
                        && php::is_array(&[&options
                            .item(&Value::from("configuration"))?
                            .item(&Value::from("choices"))?])?
                        .is_truthy()
                    {
                        let mut choices = Value::from(PhpArray::new());
                        let locale_code = match options.item(&Value::from("locale_code"))? {
                            Value::Null => this.get("defaultLocaleCode")?,
                            value => value,
                        };
                        for (key, choice) in options
                            .item(&Value::from("configuration"))?
                            .item(&Value::from("choices"))?
                            .pairs()?
                        {
                            if choice.has_item(&locale_code)?
                                && !same(&Value::from(""), &choice.item(&locale_code)?)
                            {
                                php::assign(
                                    &mut choices,
                                    &[Some(key.clone())],
                                    choice.item(&locale_code)?,
                                )?;
                                continue;
                            }
                            if false == choice.has_item(&this.get("defaultLocaleCode")?)?
                                || same(
                                    &Value::from(""),
                                    &choice.item(&this.get("defaultLocaleCode")?)?,
                                )
                            {
                                continue;
                            }
                            php::assign(
                                &mut choices,
                                &[Some(key.clone())],
                                choice.item(&this.get("defaultLocaleCode")?)?,
                            )?;
                        }
                        choices = php::array_flip(&[&choices])?;
                        php::ksort(&mut choices, &[])?;
                        return Ok(choices);
                    }
                    Ok(Value::from(PhpArray::new()))
                })
            }],
        )?
        .call(
            "setNormalizer",
            &[
                &Value::from("multiple"),
                &php::closure(move |args| {
                    let options = &args[0];
                    if php::is_array(&[&options.item(&Value::from("configuration"))?])?.is_truthy()
                        && options
                            .item(&Value::from("configuration"))?
                            .has_item(&Value::from("multiple"))?
                    {
                        return options
                            .item(&Value::from("configuration"))?
                            .item(&Value::from("multiple"));
                    }
                    Ok(Value::from(false))
                }),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_attribute_type_select".into())
}
