//! `LocaleType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/LocaleType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\LocaleType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly RepositoryInterface $localeRepository")
        .method(
            "__construct(RepositoryInterface $localeRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .method(
            "private getAvailableLocales(): array",
            get_available_locales,
        )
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
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let mut options = Value::from(php_array!["label" => "sylius.form.locale.name", "choice_loader" => Value::Null, "placeholder" => "sylius.form.locale.select", "autocomplete" => true]);
let locale = event.call("getData", &[])?;
if locale.is_a(r"Sylius\Component\Locale\Model\LocaleInterface") && !locale.call("getCode", &[])?.is_null() {
php::assign(&mut options, &[Some("disabled".into())], Value::from(true))?;
php::assign(&mut options, &[Some("choices".into())], Value::from(php_array![php::key(&intl::locale(&[&locale.call("getCode", &[])?])?)? => locale.call("getCode", &[])?]))?;
} else {
php::assign(&mut options, &[Some("choices".into())], php::array_flip(&[&this.call("getAvailableLocales", &[])?])?)?;
}
let form = event.call("getForm", &[])?;
form.call("add", &[&Value::from("code"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\LocaleType"), &options])?;
Ok(Value::Null) }) }])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_locale".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\LocaleBundle\Form\Type\LocaleType".into())
}

/// `getAvailableLocales()`.
fn get_available_locales(this: &Value, _: &[Value]) -> Outcome {
    let mut available_locales = call_static(r"Symfony\Component\Intl\Locales", "getNames", &[])?;
    let defined_locales = this.get("localeRepository")?.call("findAll", &[])?;
    for (_, locale) in defined_locales.pairs()? {
        php::unset(&mut available_locales, &locale.call("getCode", &[])?)?;
    }
    Ok(available_locales)
}
