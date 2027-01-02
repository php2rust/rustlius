//! `OrderType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/OrderType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\OrderType";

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
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("shippingAddress"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\AddressType"), &Value::from(php_array!["add_build_address_form_subscriber" => options.item(&Value::from("add_build_address_form_subscriber"))?])])?.call("add", &[&Value::from("billingAddress"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\AddressType"), &Value::from(php_array!["add_build_address_form_subscriber" => options.item(&Value::from("add_build_address_form_subscriber"))?])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Symfony\Component\Form\AbstractType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["add_build_address_form_subscriber" => true],
        )],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\OrderBundle\Form\Type\OrderType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_order".into())
}
