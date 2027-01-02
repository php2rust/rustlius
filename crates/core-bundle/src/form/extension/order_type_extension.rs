//! `OrderTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/OrderTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\OrderTypeExtension";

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
    builder
        .call(
            "add",
            &[
                &Value::from("shippingAddress"),
                &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType"),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("billingAddress"),
                &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType"),
            ],
        )?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\OrderBundle\Form\Type\OrderType"
    ]))
}
