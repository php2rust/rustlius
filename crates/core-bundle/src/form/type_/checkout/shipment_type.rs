//! `ShipmentType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Checkout/ShipmentType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Checkout\ShipmentType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private string $dataClass")
        .method("__construct(string $dataClass)", constructor)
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

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("dataClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let form = event.call("getForm", &[])?;
let shipment = event.call("getData", &[])?;
form.call("add", &[&Value::from("method"), &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodChoiceType"), &Value::from(php_array!["required" => true, "label" => "sylius.form.checkout.shipping_method", "subject" => shipment.clone(), "expanded" => true])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["data_class" => this.get("dataClass")?],
        )],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_checkout_shipment".into())
}
