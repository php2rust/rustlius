//! `CountryChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/CountryChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\CountryChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $countryRepository")
        .method(
            "__construct(RepositoryInterface $countryRepository)",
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
    this.set("countryRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call(
            "addModelTransformer",
            &[&construct(
                r"Symfony\Bridge\Doctrine\Form\DataTransformer\CollectionToArrayTransformer",
                &[],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choice_filter" => Value::Null, "choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
if same(&options.item(&Value::from("enabled"))?, &Value::from(true)) {
return this.get("countryRepository")?.call("findBy", &[&Value::from(php_array!["enabled" => options.item(&Value::from("enabled"))?])]);
}
this.get("countryRepository")?.call("findAll", &[])
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false, "enabled" => true, "label" => "sylius.form.address.country", "placeholder" => "sylius.form.country.select"])])?.call("setAllowedTypes", &[&Value::from("choice_filter"), &Value::from(php_array!["null", "callable"])])?.call("setNormalizer", &[&Value::from("choices"), &php::closure(move |args| { let options = &args[0];
let mut countries = args[1].clone();
if options.item(&Value::from("choice_filter"))?.is_truthy() {
countries = php::array_filter(&[&countries, &options.item(&Value::from("choice_filter"))?])?;
}
php::usort(&mut countries, &[&php::closure(move |args| { let first_country = &args[0];
let second_country = &args[1];
Ok(Value::from(ops::spaceship(&first_country.call("getName", &[])?, &second_country.call("getName", &[])?)))
 })])?;
Ok(countries)
 })])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_country_choice".into())
}
