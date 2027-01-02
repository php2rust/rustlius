//! `ExchangeRateType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Form/Type/ExchangeRateType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CurrencyBundle\Form\Type\ExchangeRateType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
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
    builder.call("add", &[&Value::from("ratio"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["label" => "sylius.form.exchange_rate.ratio", "required" => true, "invalid_message" => "sylius.exchange_rate.ratio.invalid", "scale" => 5, "rounding_mode" => options.item(&Value::from("rounding_mode"))?])])?;
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let exchange_rate = event.call("getData", &[])?;
let form = event.call("getForm", &[])?;
let disabled = Value::from(!exchange_rate.call("getId", &[])?.is_null());
form.call("add", &[&Value::from("sourceCurrency"), &Value::from(r"Sylius\Bundle\CurrencyBundle\Form\Type\CurrencyChoiceType"), &Value::from(php_array!["label" => "sylius.form.exchange_rate.source_currency", "required" => true, "empty_data" => false, "disabled" => disabled.clone()])])?.call("add", &[&Value::from("targetCurrency"), &Value::from(r"Sylius\Bundle\CurrencyBundle\Form\Type\CurrencyChoiceType"), &Value::from(php_array!["label" => "sylius.form.exchange_rate.target_currency", "required" => true, "empty_data" => false, "disabled" => disabled.clone()])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefault",
        &[&Value::from("rounding_mode"), &Value::from(4)],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_exchange_rate".into())
}
