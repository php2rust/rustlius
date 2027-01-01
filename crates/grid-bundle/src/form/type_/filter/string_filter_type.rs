//! `StringFilterType`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Form/Type/Filter/StringFilterType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Form\Type\Filter\StringFilterType";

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
    if !options.has_item(&Value::from("type"))? {
        builder.call("add", &[&Value::from("type"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => Value::from(php_array!["sylius.ui.contains" => "contains", "sylius.ui.not_contains" => "not_contains", "sylius.ui.equal" => "equal", "sylius.ui.not_equal" => "not_equal", "sylius.ui.empty" => "empty", "sylius.ui.not_empty" => "not_empty", "sylius.ui.starts_with" => "starts_with", "sylius.ui.ends_with" => "ends_with", "sylius.ui.in" => "in", "sylius.ui.not_in" => "not_in"])])])?;
    }
    builder.call(
        "add",
        &[
            &Value::from("value"),
            &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
            &Value::from(php_array!["required" => false, "label" => "sylius.ui.value"]),
        ],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call(
            "setDefaults",
            &[&Value::from(php_array!["data_class" => Value::Null])],
        )?
        .call("setDefined", &[&Value::from("type")])?
        .call(
            "setAllowedValues",
            &[
                &Value::from("type"),
                &Value::from(php_array![
                    "contains",
                    "not_contains",
                    "equal",
                    "not_equal",
                    "empty",
                    "not_empty",
                    "starts_with",
                    "ends_with",
                    "in",
                    "not_in"
                ]),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_grid_filter_string".into())
}
