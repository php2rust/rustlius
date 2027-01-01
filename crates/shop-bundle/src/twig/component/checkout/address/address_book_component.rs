//! `AddressBookComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Checkout/Address/AddressBookComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ShopBundle\Twig\Component\Checkout\Address\AddressBookComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(ux_components::component_tools::component_tools)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[r"Sylius\Component\Customer\Context\CustomerContextInterface"])
        .property("mixed $addressId = null")
        .property("string $field")
        .property("protected readonly CustomerContextInterface $customerContext")
        .method(
            "__construct(CustomerContextInterface $customerContext)",
            constructor,
        )
        .method("getAddresses(): array", get_addresses)
        .method("addressUpdated(): void", address_updated)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$addressId",
            "LiveProp",
            &[
                ("writable", true.into()),
                ("onUpdated", "addressUpdated".into()),
            ],
        )
        .attribute("$field", "LiveProp", &[])
        .attribute(
            "getAddresses",
            "ExposeInTemplate",
            &[("name", "addresses".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `getAddresses()`.
fn get_addresses(this: &Value, _: &[Value]) -> Outcome {
    let customer = this.get("customerContext")?.call("getCustomer", &[])?;
    Ok(
        match (match customer.clone() {
            Value::Null => Value::Null,
            object => object.call("getAddresses", &[])?,
        })
        .call("toArray", &[])?
        {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    )
}

/// `addressUpdated()`.
fn address_updated(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "emit",
        &[
            &Value::from("sylius:shop:address-updated"),
            &Value::from(
                php_array!["addressId" => this.get("addressId")?, "field" => this.get("field")?],
            ),
        ],
    )?;
    Ok(Value::Null)
}
