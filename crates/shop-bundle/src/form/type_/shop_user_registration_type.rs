//! `ShopUserRegistrationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/ShopUserRegistrationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Type\ShopUserRegistrationType";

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
        .method("getParent(): string", get_parent)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("plainPassword"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\RepeatedType"), &Value::from(php_array!["type" => r"Symfony\Component\Form\Extension\Core\Type\PasswordType", "first_options" => Value::from(php_array!["label" => "sylius.form.user.password.label", "always_empty" => false]), "second_options" => Value::from(php_array!["label" => "sylius.form.user.password.confirmation", "always_empty" => false]), "invalid_message" => "sylius.user.plainPassword.mismatch"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shop_shop_user_registration".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\User\ShopUserRegistrationType".into())
}
