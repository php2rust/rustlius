//! `AddressType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AddressType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\AddressType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Addressing\Repository\CountryRepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly CountryRepositoryInterface $countryRepository")
        .method(
            "__construct(CountryRepositoryInterface $countryRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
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
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let mut builder = args[0].clone();
    builder = construct(r"Symfonycasts\DynamicForms\DynamicFormBuilder", &[&builder])?;
    builder.call("addDependent", &[&Value::from("provinceCode"), &Value::from("countryCode"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let field = &args[0];
let country_code = &args[1];
if country_code.is_null() {
return Ok(Value::Null);
}
let country = this.get("countryRepository")?.call("findOneBy", &[&Value::from(php_array!["code" => country_code.clone()])])?;
if country.call("hasProvinces", &[])?.is_truthy() {
field.call("add", &[&Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceCodeChoiceType"), &Value::from(php_array!["country" => country.clone(), "placeholder" => "sylius.form.province.select", "label" => "sylius.form.address.province", "auto_initialize" => false])])?;
}
Ok(Value::Null) }) }])?.call("addDependent", &[&Value::from("provinceName"), &Value::from("countryCode"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let field = &args[0];
let country_code = &args[1];
if country_code.is_null() {
return Ok(Value::Null);
}
let country = this.get("countryRepository")?.call("findOneBy", &[&Value::from(php_array!["code" => country_code.clone()])])?;
if !country.call("hasProvinces", &[])?.is_truthy() {
field.call("add", &[&Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.address.province", "required" => false, "auto_initialize" => false])])?;
}
Ok(Value::Null) }) }])?;
    builder.call(
        "addEventListener",
        &[
            &Value::from("form.submit"),
            &php::closure(move |args| {
                let form_event = &args[0];
                let data = form_event.call("getData", &[])?;
                let form = form_event.call("getForm", &[])?;
                match form.call("has", &[&Value::from("provinceCode")])? {
                    value if value.is_truthy() => value,
                    _ => data.call("setProvinceCode", &[&Value::Null])?,
                };
                match form.call("has", &[&Value::from("provinceName")])? {
                    value if value.is_truthy() => value,
                    _ => data.call("setProvinceName", &[&Value::Null])?,
                };
                Ok(Value::Null)
            }),
        ],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_address".into())
}
