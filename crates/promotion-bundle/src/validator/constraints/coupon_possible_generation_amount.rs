//! `CouponPossibleGenerationAmount`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/Constraints/CouponPossibleGenerationAmount.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CouponPossibleGenerationAmount";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $message")
        .method(
            "__construct(\
                 ?array $options = null, string $message = \
                 'sylius.promotion_coupon_generator_instruction.possible_generation_amount', \
                 ?array $groups = null, mixed $payload = null)",
            constructor,
        )
        .method("getTargets(): string", get_targets)
        .method("validatedBy(): string", validated_by)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("message", args[1].clone())?;
    let options = &args[0];
    let mut groups = args[2].clone();
    let mut payload = args[3].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/promotion-bundle"),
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

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_coupon_generation_amount_validator".into())
}
