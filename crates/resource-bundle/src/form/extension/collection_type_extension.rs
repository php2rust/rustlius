//! `CollectionTypeExtension`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Extension/CollectionTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Extension\CollectionTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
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
        .method("getExtendedType(): string", get_extended_type)
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let options = &args[2];
    view.assign_item(
        "vars",
        &[Some("button_add_label".into())],
        options.item(&Value::from("button_add_label"))?,
    )?;
    view.assign_item(
        "vars",
        &[Some("button_delete_label".into())],
        options.item(&Value::from("button_delete_label"))?,
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["button_add_label" => "sylius.form.collection.add", "button_delete_label" => "sylius.form.collection.delete"])])?;
    Ok(Value::Null)
}

/// `getExtendedType()`.
fn get_extended_type(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\CollectionType".into())
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Symfony\Component\Form\Extension\Core\Type\CollectionType"
    ]))
}
