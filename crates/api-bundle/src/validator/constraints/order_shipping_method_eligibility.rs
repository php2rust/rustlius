//! `OrderShippingMethodEligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/OrderShippingMethodEligibility.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderShippingMethodEligibility";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $message")
        .property("string $methodNotAvailableMessage")
        .method(
            "__construct(\
                 ?array $options = null, string $message = \
                 'sylius.order.shipping_method_eligibility', string $methodNotAvailableMessage \
                 = 'sylius.order.shipping_method_not_available', ?array $groups = null, mixed \
                 $payload = null)",
            constructor,
        )
        .getter("getMessage(): string", "message")
        .getter(
            "getMethodNotAvailableMessage(): string",
            "methodNotAvailableMessage",
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("message", args[1].clone())?;
    this.set("methodNotAvailableMessage", args[2].clone())?;
    let options = &args[0];
    let mut groups = args[3].clone();
    let mut payload = args[4].clone();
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
            "methodNotAvailableMessage",
            match options.item(&Value::from("methodNotAvailableMessage"))? {
                Value::Null => this.get("methodNotAvailableMessage")?,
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
    Ok("sylius_api_validator_order_shipping_method_eligibility".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}
