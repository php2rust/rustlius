//! `ShippingMethodRuleCollectionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/ShippingMethodRuleCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ShippingBundle\Form\Type\Core\AbstractConfigurationCollectionType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ShippingBundle\Form\Type\Core\AbstractConfigurationCollectionType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("entry_type"),
            &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleType"),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_method_rule_collection".into())
}
