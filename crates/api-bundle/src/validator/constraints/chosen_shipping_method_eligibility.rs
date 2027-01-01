//! `ChosenShippingMethodEligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChosenShippingMethodEligibility.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenShippingMethodEligibility";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $message")
        .property("string $notFoundMessage")
        .property("string $shipmentNotFoundMessage")
        .property("string $shippingAddressNotFoundMessage")
        .method(
            "__construct(\
                 ?array $options = null, string $message = \
                 'sylius.shipping_method.not_available', string $notFoundMessage = \
                 'sylius.shipping_method.not_found', string $shipmentNotFoundMessage = \
                 'sylius.shipment.not_found', string $shippingAddressNotFoundMessage = \
                 'sylius.shipping_method.shipping_address_not_found', ?array $groups = null, \
                 mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("message", args[1].clone())?;
    this.set("notFoundMessage", args[2].clone())?;
    this.set("shipmentNotFoundMessage", args[3].clone())?;
    this.set("shippingAddressNotFoundMessage", args[4].clone())?;
    let options = &args[0];
    let mut groups = args[5].clone();
    let mut payload = args[6].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/api-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an array of options to configure the \"%s\" constraint is deprecated \
                 and will be removed in Sylius 3.0, use named arguments instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "message",
            match options.item(&Value::from("message"))? {
                Value::Null => this.get("message")?,
                value => value,
            },
        )?;
        this.set(
            "notFoundMessage",
            match options.item(&Value::from("notFoundMessage"))? {
                Value::Null => this.get("notFoundMessage")?,
                value => value,
            },
        )?;
        this.set(
            "shipmentNotFoundMessage",
            match options.item(&Value::from("shipmentNotFoundMessage"))? {
                Value::Null => this.get("shipmentNotFoundMessage")?,
                value => value,
            },
        )?;
        this.set(
            "shippingAddressNotFoundMessage",
            match options.item(&Value::from("shippingAddressNotFoundMessage"))? {
                Value::Null => this.get("shippingAddressNotFoundMessage")?,
                value => value,
            },
        )?;
        if groups.is_null() {
            groups = match options.item(&Value::from("groups"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
        if payload.is_null() {
            payload = match options.item(&Value::from("payload"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
    }
    this.call_of(
        r"Symfony\Component\Validator\Constraint",
        "__construct",
        &[&Value::Null, &groups, &payload],
    )?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_api_validator_chosen_shipping_method_eligibility".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}
