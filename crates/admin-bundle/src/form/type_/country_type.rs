//! `CountryType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CountryType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\CountryType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly RepositoryInterface $countryRepository")
        .method(
            "__construct(RepositoryInterface $countryRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private getCountryName(string $code): string",
            get_country_name,
        )
        .method(
            "private getAvailableCountries(): array",
            get_available_countries,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("countryRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let mut options = Value::from(php_array!["label" => "sylius.form.country.name", "choice_loader" => Value::Null]);
let country = event.call("getData", &[])?;
if country.is_a(r"Sylius\Component\Addressing\Model\CountryInterface") && !country.call("getCode", &[])?.is_null() {
php::assign(&mut options, &[Some("disabled".into())], Value::from(true))?;
php::assign(&mut options, &[Some("choices".into())], Value::from(php_array![php::key(&this.call("getCountryName", &[&country.call("getCode", &[])?])?)? => country.call("getCode", &[])?]))?;
} else {
php::assign(&mut options, &[Some("choices".into())], php::array_flip(&[&this.call("getAvailableCountries", &[])?])?)?;
}
let form = event.call("getForm", &[])?;
form.call("add", &[&Value::from("code"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CountryType"), &options])?;
Ok(Value::Null) }) }])?;
    builder.call("add", &[&Value::from("provinces"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceType", "label" => "sylius.form.country.provinces", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_options" => Value::from(php_array!["label" => "sylius.form.country.add_province"])])])?.call("add", &[&Value::from("enabled"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.country.enabled"])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\AddressingBundle\Form\Type\CountryType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_country".into())
}

/// `getCountryName()`.
fn get_country_name(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    intl::country(&[code])
}

/// `getAvailableCountries()`.
fn get_available_countries(this: &Value, _: &[Value]) -> Outcome {
    let mut available_countries =
        call_static(r"Symfony\Component\Intl\Countries", "getNames", &[])?;
    let defined_countries = this.get("countryRepository")?.call("findAll", &[])?;
    for (_, country) in defined_countries.pairs()? {
        php::unset(&mut available_countries, &country.call("getCode", &[])?)?;
    }
    Ok(available_countries)
}
