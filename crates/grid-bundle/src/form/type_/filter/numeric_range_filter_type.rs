//! `NumericRangeFilterType`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Form/Type/Filter/NumericRangeFilterType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Form\Type\Filter\NumericRangeFilterType";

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
    builder.call("add", &[&Value::from("greaterThan"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["label" => "sylius.ui.greater_than", "required" => false, "scale" => options.item(&Value::from("scale"))?, "rounding_mode" => options.item(&Value::from("rounding_mode"))?])])?.call("add", &[&Value::from("lessThan"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["label" => "sylius.ui.less_than", "required" => false, "scale" => options.item(&Value::from("scale"))?, "rounding_mode" => options.item(&Value::from("rounding_mode"))?])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call(
            "setDefaults",
            &[&Value::from(
                php_array!["data_class" => Value::Null, "scale" => 0, "rounding_mode" => 6],
            )],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("scale"),
                &Value::from(php_array!["string", "int"]),
            ],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("rounding_mode"),
                &Value::from(php_array!["string", "int"]),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_grid_filter_numeric_range".into())
}
