//! `ShippingMethodCalculatorExists`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/Constraint/ShippingMethodCalculatorExists.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ShippingBundle\Validator\Constraint\ShippingMethodCalculatorExists";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $invalidShippingCalculator = 'sylius.shipping_method.calculator.invalid'")
        .property("string $invalidShippingCalculatorMessage")
        .method(
            "__construct(\
                 ?array $options = null, string $invalidShippingCalculatorMessage = \
                 'sylius.shipping_method.calculator.invalid', ?string \
                 $invalidShippingCalculator = null, ?array $groups = null, mixed $payload = \
                 null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("invalidShippingCalculatorMessage", args[1].clone())?;
    let options = &args[0];
    let mut invalid_shipping_calculator = args[2].clone();
    let mut groups = args[3].clone();
    let mut payload = args[4].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/shipping-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an array of options to configure the \"%s\" constraint is deprecated \
                 and will be removed in Sylius 3.0, use named arguments instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "invalidShippingCalculatorMessage",
            match options.item(&Value::from("invalidShippingCalculatorMessage"))? {
                Value::Null => this.get("invalidShippingCalculatorMessage")?,
                value => value,
            },
        )?;
        if invalid_shipping_calculator.is_null() {
            invalid_shipping_calculator =
                match options.item(&Value::from("invalidShippingCalculator"))? {
                    Value::Null => Value::Null,
                    value => value,
                };
        }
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
    if !invalid_shipping_calculator.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/shipping-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"invalidShippingCalculator\" option of the \"%s\" constraint is \
                 deprecated and will be removed in Sylius 3.0, use \
                 \"invalidShippingCalculatorMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "invalidShippingCalculatorMessage",
            invalid_shipping_calculator.clone(),
        )?;
    }
    this.call_of(
        r"Symfony\Component\Validator\Constraint",
        "__construct",
        &[&Value::Null, &groups, &payload],
    )?;
    this.set(
        "invalidShippingCalculator",
        this.get("invalidShippingCalculatorMessage")?,
    )?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_method_calculator_exists".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("property".into())
}
