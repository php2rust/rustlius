//! `UniqueIdBasedOrderTokenAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/TokenAssigner/UniqueIdBasedOrderTokenAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\TokenAssigner\UniqueIdBasedOrderTokenAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\TokenAssigner\OrderTokenAssignerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Resource\Generator\RandomnessGeneratorInterface",
        ])
        .property("private RandomnessGeneratorInterface $generator")
        .property("private int $tokenLength")
        .method(
            "__construct(RandomnessGeneratorInterface $generator, int $tokenLength = 64)",
            constructor,
        )
        .method(
            "assignTokenValue(OrderInterface $order): void",
            assign_token_value,
        )
        .method(
            "assignTokenValueIfNotSet(OrderInterface $order): void",
            assign_token_value_if_not_set,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("generator", args[0].clone())?;
    this.set("tokenLength", args[1].clone())?;
    Ok(Value::Null)
}

/// `assignTokenValue()`.
fn assign_token_value(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    order.call(
        "setTokenValue",
        &[&this
            .get("generator")?
            .call("generateUriSafeString", &[&this.get("tokenLength")?])?],
    )?;
    Ok(Value::Null)
}

/// `assignTokenValueIfNotSet()`.
fn assign_token_value_if_not_set(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if order.call("getTokenValue", &[])?.is_null() {
        this.call("assignTokenValue", &[order])?;
    }
    Ok(Value::Null)
}
