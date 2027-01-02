//! `ZoneChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/ZoneChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private readonly RepositoryInterface $zoneRepository")
        .property("private readonly array $scopeTypes")
        .method(
            "__construct(RepositoryInterface $zoneRepository, array $scopeTypes)",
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
    this.set("zoneRepository", args[0].clone())?;
    this.set("scopeTypes", args[1].clone())?;
    assert::not_empty(&[
        &this.get("scopeTypes")?,
        &Value::from("There should be at least one scope type."),
    ])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
let mut zone_criteria = Value::from(PhpArray::new());
if !same(&options.item(&Value::from("zone_scope"))?, &Value::from("all")) {
php::assign(&mut zone_criteria, &[Some("scope".into())], Value::from(php_array![options.item(&Value::from("zone_scope"))?, "all"]))?;
}
this.get("zoneRepository")?.call("findBy", &[&zone_criteria])
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false, "label" => "sylius.form.address.zone", "placeholder" => "sylius.form.zone.select", "zone_scope" => "all"])])?;
    resolver.call(
        "setAllowedValues",
        &[
            &Value::from("zone_scope"),
            &php::array_keys(&[&this.get("scopeTypes")?])?,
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
    Ok("sylius_zone_choice".into())
}
