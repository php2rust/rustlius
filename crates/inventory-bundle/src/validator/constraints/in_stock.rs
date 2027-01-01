//! `InStock`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/InventoryBundle/Validator/Constraints/InStock.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\InventoryBundle\Validator\Constraints\InStock";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $message")
        .property("string $shortMessage")
        .property("string $stockablePath")
        .property("string $quantityPath")
        .method(
            "__construct(\
                 ?array $options = null, string $message = 'sylius.cart_item.not_available', \
                 string $shortMessage = 'sylius.cart_item.insufficient_stock', string \
                 $stockablePath = 'stockable', string $quantityPath = 'quantity', ?array \
                 $groups = null, mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): array", get_targets)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("message", args[1].clone())?;
    this.set("shortMessage", args[2].clone())?;
    this.set("stockablePath", args[3].clone())?;
    this.set("quantityPath", args[4].clone())?;
    let options = &args[0];
    let mut groups = args[5].clone();
    let mut payload = args[6].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/inventory-bundle"),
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
            "shortMessage",
            match options.item(&Value::from("shortMessage"))? {
                Value::Null => this.get("shortMessage")?,
                value => value,
            },
        )?;
        this.set(
            "stockablePath",
            match options.item(&Value::from("stockablePath"))? {
                Value::Null => this.get("stockablePath")?,
                value => value,
            },
        )?;
        this.set(
            "quantityPath",
            match options.item(&Value::from("quantityPath"))? {
                Value::Null => this.get("quantityPath")?,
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
    Ok("sylius_in_stock".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["property", "class"]))
}
