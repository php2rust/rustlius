//! `ContactType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/ContactType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\ContactType";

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
    builder.call("add", &[&Value::from("email"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\EmailType"), &Value::from(php_array!["label" => "sylius.ui.email", "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\NotBlank", &[&Value::Null, &Value::from("sylius.contact.email.not_blank")])?, construct(r"Symfony\Component\Validator\Constraints\Email", &[&Value::Null, &Value::from("sylius.contact.email.invalid")])?])])])?.call("add", &[&Value::from("message"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextareaType"), &Value::from(php_array!["label" => "sylius.ui.message", "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\NotBlank", &[&Value::Null, &Value::from("sylius.contact.message.not_blank")])?])])])?.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let options = options.clone(); php::closure(move |args| { let event = &args[0];
let email = options.item(&Value::from("email"))?;
if email.is_null() {
return Ok(Value::Null);
}
let mut data = event.call("getData", &[])?;
php::assign(&mut data, &[Some("email".into())], email.clone())?;
event.call("setData", &[&data])?;
Ok(Value::Null) }) }])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(php_array!["email" => Value::Null])],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_contact".into())
}
