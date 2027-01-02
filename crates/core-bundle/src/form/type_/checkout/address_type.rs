//! `AddressType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Checkout/AddressType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Checkout\AddressType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Component\Addressing\Comparator\AddressComparatorInterface",
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private readonly AddressComparatorInterface $addressComparator")
        .method(
            "__construct(\
                 AddressComparatorInterface $addressComparator, string $dataClass, array \
                 $validationGroups = [])",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private areAddressesDifferent(\
                 ?AddressInterface $firstAddress, ?AddressInterface $secondAddress): bool",
            are_addresses_different,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("addressComparator", args[0].clone())?;
    let data_class = &args[1];
    let validation_groups = &args[2];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("differentBillingAddress"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["mapped" => false, "required" => false, "label" => "sylius.form.checkout.addressing.different_billing_address"])])?.call("add", &[&Value::from("differentShippingAddress"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["mapped" => false, "required" => false, "label" => "sylius.form.checkout.addressing.different_shipping_address"])])?.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let form = event.call("getForm", &[])?;
assert::is_instance_of(&[&event.call("getData", &[])?, &Value::from(r"Sylius\Component\Core\Model\OrderInterface")])?;
let order = event.call("getData", &[])?;
let channel = order.call("getChannel", &[])?;
form.call("add", &[&Value::from("shippingAddress"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType"), &Value::from(php_array!["shippable" => true, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?]), "channel" => channel.clone()])])?.call("add", &[&Value::from("billingAddress"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType"), &Value::from(php_array!["constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?]), "channel" => channel.clone()])])?;
Ok(Value::Null) })])?.call("addEventListener", &[&Value::from("form.post_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let form = event.call("getForm", &[])?;
assert::is_instance_of(&[&event.call("getData", &[])?, &Value::from(r"Sylius\Component\Core\Model\OrderInterface")])?;
let order = event.call("getData", &[])?;
let are_addresses_different = this.call("areAddressesDifferent", &[&order.call("getBillingAddress", &[])?, &order.call("getShippingAddress", &[])?])?;
form.call("get", &[&Value::from("differentBillingAddress")])?.call("setData", &[&are_addresses_different])?;
form.call("get", &[&Value::from("differentShippingAddress")])?.call("setData", &[&are_addresses_different])?;
Ok(Value::Null) }) }])?.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let options = options.clone(); php::closure(move |args| { let event = &args[0];
let form = event.call("getForm", &[])?;
let resource = event.call("getData", &[])?;
let customer = options.item(&Value::from("customer"))?;
assert::is_instance_of(&[&resource, &Value::from(r"Sylius\Component\Customer\Model\CustomerAwareInterface")])?;
let resource_customer = resource.call("getCustomer", &[])?;
if (customer.is_null() && resource_customer.is_null()) || (!resource_customer.is_null() && resource_customer.call("getUser", &[])?.is_null()) || !same(&resource_customer, &customer) {
form.call("add", &[&Value::from("customer"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\Customer\CustomerCheckoutGuestType"), &Value::from(php_array!["constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?])])])?;
}
Ok(Value::Null) }) }])?.call("addEventListener", &[&Value::from("form.pre_submit"), &{ let options = options.clone(); php::closure(move |args| { let event = &args[0];
let mut order_data = event.call("getData", &[])?;
let order = options.item(&Value::from("data"))?;
let channel = order.call("getChannel", &[])?;
let different_billing_address = match order_data.item(&Value::from("differentBillingAddress"))? { Value::Null => Value::from(false), value => value };
let different_shipping_address = match order_data.item(&Value::from("differentShippingAddress"))? { Value::Null => Value::from(false), value => value };
if different_billing_address.is_truthy() || different_shipping_address.is_truthy() {
return Ok(Value::Null);
}
if order_data.has_item(&Value::from("billingAddress"))? && !channel.call("isShippingAddressInCheckoutRequired", &[])?.is_truthy() {
{ let value = order_data.item(&Value::from("billingAddress"))?; php::assign(&mut order_data, &[Some("shippingAddress".into())], value)?; }
}
if order_data.has_item(&Value::from("shippingAddress"))? && channel.call("isShippingAddressInCheckoutRequired", &[])?.is_truthy() {
{ let value = order_data.item(&Value::from("shippingAddress"))?; php::assign(&mut order_data, &[Some("billingAddress".into())], value)?; }
}
event.call("setData", &[&order_data])?;
Ok(Value::Null) }) }])?.call("addEventListener", &[&Value::from("form.pre_submit"), &php::closure(move |args| { let event = &args[0];
let mut order_data = event.call("getData", &[])?;
let form = event.call("getForm", &[])?;
if php::array_key_exists(&[&Value::from("customer"), &order_data])?.is_truthy() && !form.call("has", &[&Value::from("customer")])?.is_truthy() {
php::unset(&mut order_data, &Value::from("customer"))?;
event.call("setData", &[&order_data])?;
}
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call("setDefaults", &[&Value::from(php_array!["customer" => Value::Null, "csrf_message" => "sylius.checkout.addressing.csrf_error"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_checkout_address".into())
}

/// `areAddressesDifferent()`.
fn are_addresses_different(this: &Value, args: &[Value]) -> Outcome {
    let first_address = &args[0];
    let second_address = &args[1];
    if first_address.is_null() || second_address.is_null() {
        return Ok(Value::from(false));
    }
    Ok(Value::from(
        !this
            .get("addressComparator")?
            .call("equal", &[first_address, second_address])?
            .is_truthy(),
    ))
}
