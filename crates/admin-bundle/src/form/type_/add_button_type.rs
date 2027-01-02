//! `AddButtonType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AddButtonType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\AddButtonType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .register();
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
    resolver
        .call(
            "setDefault",
            &[&Value::from("types"), &Value::from(PhpArray::new())],
        )?
        .call(
            "setAllowedTypes",
            &[&Value::from("types"), &Value::from("array")],
        )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ButtonType".into())
}
