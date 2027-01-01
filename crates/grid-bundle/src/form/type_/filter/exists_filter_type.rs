//! `ExistsFilterType`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Form/Type/Filter/ExistsFilterType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Form\Type\Filter\ExistsFilterType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => Value::from(php_array!["sylius.ui.no_label" => false, "sylius.ui.yes_label" => true]), "choice_values" => Value::from(php_array![false, true]), "data_class" => Value::Null, "required" => false, "placeholder" => false])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_grid_filter_exists".into())
}
