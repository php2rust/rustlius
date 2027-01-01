//! `DateFilterType`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Form/Type/Filter/DateFilterType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Form\Type\Filter\DateFilterType";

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
    builder.call("add", &[&Value::from("from"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.ui.from", "date_widget" => "single_text", "time_widget" => "single_text", "required" => false])])?.call("add", &[&Value::from("to"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.ui.to", "date_widget" => "single_text", "time_widget" => "single_text", "required" => false])])?;
    builder.call("get", &[&Value::from("from")])?.call(
        "addViewTransformer",
        &[&construct(
            r"Sylius\Bundle\GridBundle\Form\DataTransformer\DateTimeFilterTransformer",
            &[&Value::from("from")],
        )?],
    )?;
    builder.call("get", &[&Value::from("to")])?.call(
        "addViewTransformer",
        &[&construct(
            r"Sylius\Bundle\GridBundle\Form\DataTransformer\DateTimeFilterTransformer",
            &[&Value::from("to")],
        )?],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(php_array!["data_class" => Value::Null])],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_grid_filter_date".into())
}
