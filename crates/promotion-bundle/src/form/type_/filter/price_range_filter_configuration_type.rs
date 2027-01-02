//! `PriceRangeFilterConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Filter/PriceRangeFilterConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Form\Type\Filter\PriceRangeFilterConfigurationType";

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
    builder.call("add", &[&Value::from("min"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["required" => false, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Type", &[&Value::from("numeric"), &Value::Null, &Value::from(php_array!["sylius"])])?]), "currency" => options.item(&Value::from("currency"))?])])?.call("add", &[&Value::from("max"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["required" => false, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Type", &[&Value::from("numeric"), &Value::Null, &Value::from(php_array!["sylius"])])?]), "currency" => options.item(&Value::from("currency"))?])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setRequired", &[&Value::from("currency")])?
        .call(
            "setAllowedTypes",
            &[&Value::from("currency"), &Value::from("string")],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_action_filter_price_range_configuration".into())
}
