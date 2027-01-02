//! `UserResetPasswordType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/Type/UserResetPasswordType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Form\Type\UserResetPasswordType";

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
    builder.call("add", &[&Value::from("password"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\RepeatedType"), &Value::from(php_array!["type" => r"Symfony\Component\Form\Extension\Core\Type\PasswordType", "first_options" => Value::from(php_array!["label" => "sylius.form.user.password.label"]), "second_options" => Value::from(php_array!["label" => "sylius.form.user.password.confirmation"]), "invalid_message" => "sylius.user.plainPassword.mismatch"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_user_reset_password".into())
}
