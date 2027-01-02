//! `CreditCardType`.
//!
//! Upstream: payum/payum-bundle/Form/Type/CreditCardType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Form\Type\CreditCardType";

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
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("holder"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "form.credit_card.holder"])])?.call("add", &[&Value::from("number"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "form.credit_card.number"])])?.call("add", &[&Value::from("securityCode"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "form.credit_card.security_code"])])?.call("add", &[&Value::from("expireAt"), &Value::from(r"Payum\Bundle\PayumBundle\Form\Type\CreditCardExpirationDateType"), &Value::from(php_array!["input" => "datetime", "widget" => "choice", "label" => "form.credit_card.expire_at"])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["data_class" => r"Payum\Core\Model\CreditCard", "validation_groups" => Value::from(php_array!["Payum"]), "label" => false, "translation_domain" => "PayumBundle"])])?;
    Ok(Value::Null)
}
