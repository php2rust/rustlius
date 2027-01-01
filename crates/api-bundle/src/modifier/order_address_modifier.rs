//! `OrderAddressModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Modifier/OrderAddressModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Modifier\OrderAddressModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Modifier\OrderAddressModifierInterface"])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\ApiBundle\Mapper\AddressMapperInterface",
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private StateMachineInterface $stateMachine")
        .property("private AddressMapperInterface $addressMapper")
        .method(
            "__construct(\
                 StateMachineInterface $stateMachine, AddressMapperInterface $addressMapper)",
            constructor,
        )
        .method(
            "modify(\
                 OrderInterface $order, ?AddressInterface $billingAddress, ?AddressInterface \
                 $shippingAddress = null): OrderInterface",
            modify,
        )
        .method(
            "private setBillingAddress(\
                 OrderInterface $order, ?AddressInterface $oldBillingAddress, ?AddressInterface \
                 $billingAddress): void",
            set_billing_address,
        )
        .method(
            "private setShippingAddress(\
                 OrderInterface $order, ?AddressInterface $oldShippingAddress, \
                 ?AddressInterface $shippingAddress): void",
            set_shipping_address,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    this.set("addressMapper", args[1].clone())?;
    Ok(Value::Null)
}

/// `modify()`.
fn modify(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let mut billing_address = args[1].clone();
    let mut shipping_address = args[2].clone();
    assert::is_true(&[
        &this.get("stateMachine")?.call(
            "can",
            &[
                order,
                &Value::from("sylius_order_checkout"),
                &Value::from("address"),
            ],
        )?,
        &php::sprintf(&[
            &Value::from("Order with %s token cannot be addressed."),
            &order.call("getTokenValue", &[])?,
        ])?,
    ])?;
    let channel = order.call("getChannel", &[])?;
    assert::not_null(&[
        &channel,
        &Value::from("Channel is required, but not provided."),
    ])?;
    if channel
        .call("isShippingAddressInCheckoutRequired", &[])?
        .is_truthy()
    {
        assert::not_null(&[
            &shipping_address,
            &Value::from("Shipping address is required, but not provided."),
        ])?;
        billing_address = match billing_address.clone() {
            Value::Null => php::clone(&shipping_address)?,
            value => value,
        };
    } else {
        assert::not_null(&[
            &billing_address,
            &Value::from("Billing address is required, but not provided."),
        ])?;
        shipping_address = match shipping_address.clone() {
            Value::Null => php::clone(&billing_address)?,
            value => value,
        };
    }
    let old_billing_address = order.call("getBillingAddress", &[])?;
    let old_shipping_address = order.call("getShippingAddress", &[])?;
    this.call(
        "setBillingAddress",
        &[order, &old_billing_address, &billing_address],
    )?;
    this.call(
        "setShippingAddress",
        &[order, &old_shipping_address, &shipping_address],
    )?;
    this.get("stateMachine")?.call(
        "apply",
        &[
            order,
            &Value::from("sylius_order_checkout"),
            &Value::from("address"),
        ],
    )?;
    Ok(order.clone())
}

/// `setBillingAddress()`.
fn set_billing_address(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let old_billing_address = &args[1];
    let billing_address = &args[2];
    if !old_billing_address.is_null() {
        order.call(
            "setBillingAddress",
            &[&this
                .get("addressMapper")?
                .call("mapExisting", &[old_billing_address, billing_address])?],
        )?;
        return Ok(Value::Null);
    }
    order.call("setBillingAddress", &[billing_address])?;
    Ok(Value::Null)
}

/// `setShippingAddress()`.
fn set_shipping_address(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let old_shipping_address = &args[1];
    let shipping_address = &args[2];
    if !old_shipping_address.is_null() {
        order.call(
            "setShippingAddress",
            &[&this
                .get("addressMapper")?
                .call("mapExisting", &[old_shipping_address, shipping_address])?],
        )?;
        return Ok(Value::Null);
    }
    order.call("setShippingAddress", &[shipping_address])?;
    Ok(Value::Null)
}
