//! `ChannelBasedOrderTotalGreaterThanOrEqualConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping/Rule/ChannelBasedOrderTotalGreaterThanOrEqualConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Shipping\Rule\ChannelBasedOrderTotalGreaterThanOrEqualConfigurationType";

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
        .register();
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["entry_type" => r"Sylius\Bundle\CoreBundle\Form\Type\Shipping\Rule\OrderTotalGreaterThanOrEqualConfigurationType", "entry_options" => php::closure(move |args| { let channel = &args[0];
Ok(Value::from(php_array!["label" => channel.call("getName", &[])?, "currency" => channel.call("getBaseCurrency", &[])?.call("getCode", &[])?]))
 })])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\ChannelCollectionType".into())
}
