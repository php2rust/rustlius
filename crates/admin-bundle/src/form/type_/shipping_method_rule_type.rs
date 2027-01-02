//! `ShippingMethodRuleType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ShippingMethodRuleType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ShippingMethodRuleType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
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
    builder.call(
        "add",
        &[
            &Value::from("type"),
            &Value::from(r"Symfony\Component\Form\Extension\Core\Type\HiddenType"),
        ],
    )?;
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let options = &args[2];
    view.assign_item(
        "vars",
        &[Some("types".into())],
        options.item(&Value::from("types"))?,
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefault",
        &[&Value::from("types"), &Value::from(PhpArray::new())],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_shipping_method_rule".into())
}
