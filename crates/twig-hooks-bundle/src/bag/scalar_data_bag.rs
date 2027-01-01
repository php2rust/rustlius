//! `ScalarDataBag`.
//!
//! Upstream: sylius/twig-hooks/src/Bag/ScalarDataBag.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Bag\ScalarDataBag";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\TwigHooks\Bag\DataBag")
        .implements(&[r"Sylius\TwigHooks\Bag\ScalarDataBagInterface"])
        .method("__construct(array $container = [])", constructor)
        .method("offsetSet(mixed $offset, mixed $value): void", offset_set)
        .method(
            "private validateValues(array $values): void",
            validate_values,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let container = &args[0];
    this.call("validateValues", &[container])?;
    this.call_of(r"Sylius\TwigHooks\Bag\DataBag", "__construct", &[container])?;
    Ok(Value::Null)
}

/// `offsetSet()`.
fn offset_set(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let value = &args[1];
    if !php::is_scalar(&[value])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("The value must be a scalar.")],
        )?);
    }
    this.call_of(
        r"Sylius\TwigHooks\Bag\DataBag",
        "offsetSet",
        &[offset, value],
    )?;
    Ok(Value::Null)
}

/// `validateValues()`.
fn validate_values(this: &Value, args: &[Value]) -> Outcome {
    let values = &args[0];
    for (_, value) in values.pairs()? {
        if php::is_array(&[&value])?.is_truthy() {
            this.call("validateValues", &[&value])?;
            continue;
        }
        if !php::is_scalar(&[&value])?.is_truthy() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&Value::from("The value must be a scalar.")],
            )?);
        }
    }
    Ok(Value::Null)
}
