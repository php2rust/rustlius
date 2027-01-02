//! `PerUnitRateConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Calculator/PerUnitRateConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ShippingBundle\Form\Type\Calculator\PerUnitRateConfigurationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("amount"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => "sylius.form.shipping_calculator.per_unit_rate_configuration.amount", "currency" => options.item(&Value::from("currency"))?])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call(
            "setDefaults",
            &[&Value::from(php_array!["data_class" => Value::Null])],
        )?
        .call("setRequired", &[&Value::from("currency")])?
        .call(
            "setAllowedTypes",
            &[&Value::from("currency"), &Value::from("string")],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_calculator_per_unit_rate".into())
}
