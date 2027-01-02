//! `ShippingMethodTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/ShippingMethodTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\ShippingMethodTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\AbstractTypeExtension")
.import(&[r"Sylius\Bundle\ShippingBundle\Validator\GroupsGenerator\ShippingMethodConfigurationGroupsGenerator", r"Symfony\Component\Form\FormBuilderInterface", r"Symfony\Component\OptionsResolver\OptionsResolver"])
.property("private ShippingMethodConfigurationGroupsGenerator $configurationGroupsGenerator")
.method("__construct(\
                 ShippingMethodConfigurationGroupsGenerator $configurationGroupsGenerator)", constructor)
.method("buildForm(FormBuilderInterface $builder, array $options): void", build_form)
.method("configureOptions(OptionsResolver $resolver): void", configure_options)
.method("static getExtendedTypes(): iterable", get_extended_types)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("configurationGroupsGenerator", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("zone"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneChoiceType"), &Value::from(php_array!["label" => "sylius.form.shipping_method.zone", "zone_scope" => "shipping"])])?.call("add", &[&Value::from("taxCategory"), &Value::from(r"Sylius\Bundle\TaxationBundle\Form\Type\TaxCategoryChoiceType"), &Value::from(php_array!["required" => false, "placeholder" => "---", "label" => "sylius.form.shipping_method.tax_category"])])?.call("add", &[&Value::from("channels"), &Value::from(r"Sylius\Bundle\ChannelBundle\Form\Type\ChannelChoiceType"), &Value::from(php_array!["multiple" => true, "expanded" => true, "label" => "sylius.form.shipping_method.channels"])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["validation_groups" => this.get("configurationGroupsGenerator")?],
        )],
    )?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodType"
    ]))
}
