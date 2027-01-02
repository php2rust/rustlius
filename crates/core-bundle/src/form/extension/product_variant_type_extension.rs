//! `ProductVariantTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/ProductVariantTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\ProductVariantTypeExtension";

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
    builder.call("add", &[&Value::from("version"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\HiddenType")])?.call("add", &[&Value::from("tracked"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.variant.tracked", "help" => "sylius.form.variant.tracked_help"])])?.call("add", &[&Value::from("shippingRequired"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.variant.shipping_required"])])?.call("add", &[&Value::from("onHand"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.variant.on_hand"])])?.call("add", &[&Value::from("width"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.variant.width", "invalid_message" => "sylius.product_variant.width.invalid"])])?.call("add", &[&Value::from("height"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.variant.height", "invalid_message" => "sylius.product_variant.height.invalid"])])?.call("add", &[&Value::from("depth"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.variant.depth", "invalid_message" => "sylius.product_variant.depth.invalid"])])?.call("add", &[&Value::from("weight"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.variant.weight", "invalid_message" => "sylius.product_variant.weight.invalid"])])?.call("add", &[&Value::from("taxCategory"), &Value::from(r"Sylius\Bundle\TaxationBundle\Form\Type\TaxCategoryChoiceType"), &Value::from(php_array!["required" => false, "placeholder" => "---", "label" => "sylius.form.product_variant.tax_category"])])?.call("add", &[&Value::from("shippingCategory"), &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingCategoryChoiceType"), &Value::from(php_array!["required" => false, "placeholder" => "sylius.ui.no_requirement", "label" => "sylius.form.product_variant.shipping_category"])])?;
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let product_variant = event.call("getData", &[])?;
event.call("getForm", &[])?.call("add", &[&Value::from("channelPricings"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\ChannelCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\CoreBundle\Form\Type\Product\ChannelPricingType", "entry_options" => { let product_variant = product_variant.clone(); php::closure(move |args| { let channel = &args[0];
Ok(Value::from(php_array!["channel" => channel.clone(), "product_variant" => product_variant.clone(), "required" => false]))
 }) }, "label" => "sylius.form.variant.price"])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantType"
    ]))
}
