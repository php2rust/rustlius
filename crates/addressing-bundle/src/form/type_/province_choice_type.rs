//! `ProvinceChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/ProvinceChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $provinceRepository")
        .method(
            "__construct(RepositoryInterface $provinceRepository)",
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
    this.set("provinceRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
if options.item(&Value::from("country"))?.is_null() {
return this.get("provinceRepository")?.call("findAll", &[]);
}
options.item(&Value::from("country"))?.call("getProvinces", &[])
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false, "country" => Value::Null, "label" => "sylius.form.address.province", "placeholder" => "sylius.form.province.select"])])?;
    resolver.call(
        "addAllowedTypes",
        &[
            &Value::from("country"),
            &Value::from(php_array![
                "null",
                r"Sylius\Component\Addressing\Model\CountryInterface"
            ]),
        ],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_province_choice".into())
}
