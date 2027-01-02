//! `AddressType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/Checkout/AddressType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Type\Checkout\AddressType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let form = event.call("getForm", &[])?;
assert::is_instance_of(&[&event.call("getData", &[])?, &Value::from(r"Sylius\Component\Core\Model\OrderInterface")])?;
let order = event.call("getData", &[])?;
let channel = order.call("getChannel", &[])?;
form.call("add", &[&Value::from("shippingAddress"), &Value::from(r"Sylius\Bundle\ShopBundle\Form\Type\AddressType"), &Value::from(php_array!["shippable" => true, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?]), "channel" => channel.clone()])])?.call("add", &[&Value::from("billingAddress"), &Value::from(r"Sylius\Bundle\ShopBundle\Form\Type\AddressType"), &Value::from(php_array!["constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?]), "channel" => channel.clone()])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\Checkout\AddressType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shop_checkout_address".into())
}
