//! `ShippingMethodRuleType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/ShippingMethodRuleType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(
            r"Sylius\Bundle\ShippingBundle\Form\Type\AbstractConfigurableShippingMethodElementType",
        )
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options = []): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\ShippingBundle\Form\Type\AbstractConfigurableShippingMethodElementType",
        "buildForm",
        &[builder, options],
    )?;
    builder.call(
        "add",
        &[
            &Value::from("type"),
            &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleChoiceType"),
            &Value::from(php_array!["label" => "sylius.form.shipping_method_rule.type"]),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_method_rule".into())
}
