//! `UserLoginType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/Type/UserLoginType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Form\Type\UserLoginType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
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
    builder
        .call(
            "add",
            &[
                &Value::from("_username"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.user.email"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("_password"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\PasswordType"),
                &Value::from(php_array!["label" => "sylius.form.user.password.label"]),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_user_security_login".into())
}
