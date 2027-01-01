//! `CatalogPromotionActionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/Constraints/CatalogPromotionActionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Validator\Constraints\CatalogPromotionActionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $invalidType = 'sylius.catalog_promotion_action.type.invalid'")
        .property("string $invalidTypeMessage")
        .method(
            "__construct(\
                 ?array $options = null, string $invalidTypeMessage = \
                 'sylius.catalog_promotion_action.type.invalid', ?string $invalidType = null, \
                 ?array $groups = null, mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("invalidTypeMessage", args[1].clone())?;
    let options = &args[0];
    let mut invalid_type = args[2].clone();
    let mut groups = args[3].clone();
    let mut payload = args[4].clone();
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
            "invalidTypeMessage",
            match options.item(&Value::from("invalidTypeMessage"))? {
                Value::Null => this.get("invalidTypeMessage")?,
                value => value,
            },
        )?;
        if invalid_type.is_null() {
            invalid_type = match options.item(&Value::from("invalidType"))? {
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
    if !invalid_type.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/promotion-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"invalidType\" option of the \"%s\" constraint is deprecated and will be \
                 removed in Sylius 3.0, use \"invalidTypeMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set("invalidTypeMessage", invalid_type.clone())?;
    }
    this.call_of(
        r"Symfony\Component\Validator\Constraint",
        "__construct",
        &[&Value::Null, &groups, &payload],
    )?;
    this.set("invalidType", this.get("invalidTypeMessage")?)?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_catalog_promotion_action_type_validator".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}
