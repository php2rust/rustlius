//! `ResetPasswordType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ResetPasswordType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ResetPasswordType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private array $validationGroups")
        .method("__construct(array $validationGroups = [])", constructor)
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

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("validationGroups", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("password"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\RepeatedType"), &Value::from(php_array!["type" => r"Symfony\Component\Form\Extension\Core\Type\PasswordType", "first_name" => "newPassword", "first_options" => Value::from(php_array!["label" => "sylius.form.admin.reset_password.password.label"]), "second_name" => "confirmNewPassword", "second_options" => Value::from(php_array!["label" => "sylius.form.admin.reset_password.password.confirmation"]), "invalid_message" => "sylius.admin.reset_password.mismatch"])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["data_class" => r"Sylius\Bundle\AdminBundle\Form\Model\PasswordReset", "validation_groups" => this.get("validationGroups")?])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_reset_password".into())
}
