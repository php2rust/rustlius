//! `ProductOptionAutocompleteType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductOptionAutocompleteType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionAutocompleteType";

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
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["choice_name" => "name", "resource" => "sylius.product_option"],
        )],
    )?;
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    view.assign_item(
        "vars",
        &[Some("remote_criteria_type".into())],
        "contains".into(),
    )?;
    view.assign_item(
        "vars",
        &[Some("remote_criteria_name".into())],
        "phrase".into(),
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceAutocompleteChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_option_autocomplete_choice".into())
}
