//! `ZoneCodeChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/ZoneCodeChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneCodeChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $zoneRepository")
        .method(
            "__construct(RepositoryInterface $zoneRepository)",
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
    this.set("zoneRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addModelTransformer", &[&construct(r"Symfony\Component\Form\ReversedTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&this.get("zoneRepository")?, &Value::from("code")])?])?])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choice_filter" => Value::Null, "choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
let mut zones = this.get("zoneRepository")?.call("findAll", &[])?;
if options.item(&Value::from("choice_filter"))?.is_truthy() {
zones = php::array_filter(&[&zones, &options.item(&Value::from("choice_filter"))?])?;
}
Ok(zones)
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false, "label" => "sylius.form.zone.types.zone", "placeholder" => "sylius.form.zone.select"])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_zone_code_choice".into())
}
