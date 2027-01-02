//! `CustomerProfileType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Form/Type/CustomerProfileType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerProfileType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("firstName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.customer.first_name"])])?.call("add", &[&Value::from("lastName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.customer.last_name"])])?.call("add", &[&Value::from("email"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\EmailType"), &Value::from(php_array!["label" => "sylius.form.customer.email"])])?.call("add", &[&Value::from("birthday"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\BirthdayType"), &Value::from(php_array!["label" => "sylius.form.customer.birthday", "widget" => "single_text", "required" => false])])?.call("add", &[&Value::from("gender"), &Value::from(r"Sylius\Bundle\CustomerBundle\Form\Type\GenderType"), &Value::from(php_array!["label" => "sylius.form.customer.gender"])])?.call("add", &[&Value::from("phoneNumber"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.customer.phone_number"])])?.call("add", &[&Value::from("subscribedToNewsletter"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.customer.subscribed_to_newsletter"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_customer_profile".into())
}
