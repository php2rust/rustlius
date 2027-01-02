//! `ProductVariantGenerationTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/ProductVariantGenerationTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Extension\ProductVariantGenerationTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let product_variant = event.call("getData", &[])?;
event.call("getForm", &[])?.call("add", &[&Value::from("channelPricings"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\ChannelCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\CoreBundle\Form\Type\Product\ChannelPricingType", "entry_options" => { let product_variant = product_variant.clone(); php::closure(move |args| { let channel = &args[0];
Ok(Value::from(php_array!["channel" => channel.clone(), "product_variant" => product_variant.clone()]))
 }) }, "label" => "sylius.form.variant.price"])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantGenerationType"
    ]))
}
