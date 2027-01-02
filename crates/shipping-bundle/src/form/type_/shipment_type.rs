//! `ShipmentType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/ShipmentType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Form\Type\ShipmentType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("state"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => Value::from(php_array!["sylius.form.shipment.states.cart" => "cart", "sylius.form.shipment.states.ready" => "ready", "sylius.form.shipment.states.shipped" => "shipped", "sylius.form.shipment.states.cancelled" => "cancelled"]), "label" => "sylius.form.shipment.state"])])?.call("add", &[&Value::from("tracking"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.shipment.tracking_code", "required" => false])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipment".into())
}
