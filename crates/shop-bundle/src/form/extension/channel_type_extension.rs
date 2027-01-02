//! `ChannelTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Extension/ChannelTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Extension\ChannelTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    if php::class_exists(&[&Value::from(
        r"\Sylius\Bundle\ThemeBundle\Form\Type\ThemeNameChoiceType",
    )])?
    .is_truthy()
    {
        builder.call("add", &[&Value::from("themeName"), &Value::from(r"Sylius\Bundle\ThemeBundle\Form\Type\ThemeNameChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.theme", "required" => false, "empty_data" => Value::Null, "placeholder" => "sylius.ui.no_theme"])])?;
    }
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\ChannelBundle\Form\Type\ChannelType"
    ]))
}
