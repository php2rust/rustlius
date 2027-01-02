//! `UnitPercentageDiscountConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Action/UnitPercentageDiscountConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Form\Type\Action\UnitPercentageDiscountConfigurationType";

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
    builder.call("add", &[&Value::from("percentage"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\PercentType"), &Value::from(php_array!["label" => "sylius.form.promotion_action.percentage_discount_configuration.percentage", "html5" => true, "scale" => 2])])?.call("add", &[&Value::from("filters"), &Value::from(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionFilterCollectionType"), &Value::from(php_array!["label" => "sylius.form.promotion_action.filters", "required" => false, "currency" => options.item(&Value::from("currency"))?])])?;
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
    Ok("sylius_promotion_action_unit_percentage_discount_configuration".into())
}
