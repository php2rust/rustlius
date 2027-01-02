//! `ShopBillingDataType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/ShopBillingDataType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\ShopBillingDataType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private string $dataClass")
        .method("__construct(string $dataClass)", constructor)
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("dataClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("taxId"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.channel.billing_data.tax_id", "required" => false])])?.call("add", &[&Value::from("company"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.channel.billing_data.company"])])?.call("add", &[&Value::from("countryCode"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\CountryCodeChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.billing_data.country", "enabled" => true, "required" => false])])?.call("add", &[&Value::from("street"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.channel.billing_data.street", "required" => false])])?.call("add", &[&Value::from("city"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.channel.billing_data.city", "required" => false])])?.call("add", &[&Value::from("postcode"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.channel.billing_data.postcode", "required" => false])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefault",
        &[&Value::from("data_class"), &this.get("dataClass")?],
    )?;
    Ok(Value::Null)
}
