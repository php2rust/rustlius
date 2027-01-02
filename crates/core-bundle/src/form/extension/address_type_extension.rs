//! `AddressTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/AddressTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\AddressTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): array", get_extended_types)
        .register();
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setDefault", &[&Value::from("channel"), &Value::Null])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("channel"),
                &Value::from(php_array![
                    "null",
                    r"Sylius\Component\Core\Model\ChannelInterface"
                ]),
            ],
        )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    let channel = options.item(&Value::from("channel"))?;
    if channel.is_null()
        || same(
            &channel
                .call("getEnabledCountries", &[])?
                .call("count", &[])?,
            &Value::from(0),
        )
    {
        return Ok(Value::Null);
    }
    let old_country_code_field = builder.call("get", &[&Value::from("countryCode")])?;
    let country_code_field = builder.call("create", &[&old_country_code_field.call("getName", &[])?, &php::class_of(&old_country_code_field.call("getType", &[])?.call("getInnerType", &[])?), &php::array_replace(&[&old_country_code_field.call("getOptions", &[])?, &Value::from(php_array!["choices" => channel.call("getEnabledCountries", &[])?.call("toArray", &[])?])])?])?;
    builder.call("add", &[&country_code_field])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType"
    ]))
}
