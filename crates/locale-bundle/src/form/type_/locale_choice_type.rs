//! `LocaleChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Form/Type/LocaleChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Form\Type\LocaleChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $localeRepository")
        .method(
            "__construct(RepositoryInterface $localeRepository)",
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
    this.set("localeRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Symfony\Component\Form\AbstractType",
        "buildForm",
        &[builder, options],
    )?;
    if same(&Value::from(true), &options.item(&Value::from("multiple"))?) {
        builder.call(
            "addViewTransformer",
            &[
                &construct(
                    r"Symfony\Bridge\Doctrine\Form\DataTransformer\CollectionToArrayTransformer",
                    &[],
                )?,
                &Value::from(true),
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Symfony\Component\Form\AbstractType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |_| { let this = &this; this.get("localeRepository")?.call("findAll", &[])
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false, "label" => "sylius.form.locale.locale", "placeholder" => "sylius.form.locale.select"])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_locale_choice".into())
}
