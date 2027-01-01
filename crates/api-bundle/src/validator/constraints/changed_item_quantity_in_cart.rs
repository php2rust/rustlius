//! `ChangedItemQuantityInCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChangedItemQuantityInCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChangedItemQuantityInCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Validator\Constraint")
.property("string $productVariantNotLongerAvailable = 'sylius.product_variant.not_longer_available'")
.property("string $productVariantNotSufficient = 'sylius.product_variant.not_sufficient'")
.property("string $productNotExistMessage")
.property("string $productVariantNotLongerAvailableMessage")
.property("string $productVariantNotSufficientMessage")
.method("__construct(\
                 ?array $options = null, string $productNotExistMessage = \
                 'sylius.product.not_exist', string $productVariantNotLongerAvailableMessage = \
                 'sylius.product_variant.not_longer_available', string \
                 $productVariantNotSufficientMessage = 'sylius.product_variant.not_sufficient', \
                 ?string $productVariantNotLongerAvailable = null, ?string \
                 $productVariantNotSufficient = null, ?array $groups = null, mixed $payload = \
                 null)", constructor)
.method("validatedBy(): string", validated_by)
.method("getTargets(): string", get_targets)
.register();
}

/// `__construct()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productNotExistMessage", args[1].clone())?;
    this.set("productVariantNotLongerAvailableMessage", args[2].clone())?;
    this.set("productVariantNotSufficientMessage", args[3].clone())?;
    let options = &args[0];
    let mut product_variant_not_longer_available = args[4].clone();
    let mut product_variant_not_sufficient = args[5].clone();
    let mut groups = args[6].clone();
    let mut payload = args[7].clone();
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
            "productNotExistMessage",
            match options.item(&Value::from("productNotExistMessage"))? {
                Value::Null => this.get("productNotExistMessage")?,
                value => value,
            },
        )?;
        this.set(
            "productVariantNotLongerAvailableMessage",
            match options.item(&Value::from("productVariantNotLongerAvailableMessage"))? {
                Value::Null => this.get("productVariantNotLongerAvailableMessage")?,
                value => value,
            },
        )?;
        this.set(
            "productVariantNotSufficientMessage",
            match options.item(&Value::from("productVariantNotSufficientMessage"))? {
                Value::Null => this.get("productVariantNotSufficientMessage")?,
                value => value,
            },
        )?;
        if product_variant_not_longer_available.is_null() {
            product_variant_not_longer_available =
                match options.item(&Value::from("productVariantNotLongerAvailable"))? {
                    Value::Null => Value::Null,
                    value => value,
                };
        }
        if product_variant_not_sufficient.is_null() {
            product_variant_not_sufficient =
                match options.item(&Value::from("productVariantNotSufficient"))? {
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
    if !product_variant_not_longer_available.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/api-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"productVariantNotLongerAvailable\" option of the \"%s\" constraint is \
                 deprecated and will be removed in Sylius 3.0, use \
                 \"productVariantNotLongerAvailableMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "productVariantNotLongerAvailableMessage",
            product_variant_not_longer_available,
        )?;
    }
    if !product_variant_not_sufficient.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/api-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"productVariantNotSufficient\" option of the \"%s\" constraint is \
                 deprecated and will be removed in Sylius 3.0, use \
                 \"productVariantNotSufficientMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "productVariantNotSufficientMessage",
            product_variant_not_sufficient,
        )?;
    }
    this.call_of(
        r"Symfony\Component\Validator\Constraint",
        "__construct",
        &[&Value::Null, &groups, &payload],
    )?;
    this.set(
        "productVariantNotLongerAvailable",
        this.get("productVariantNotLongerAvailableMessage")?,
    )?;
    this.set(
        "productVariantNotSufficient",
        this.get("productVariantNotSufficientMessage")?,
    )?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_api_validator_changed_item_quantity_in_cart".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}
