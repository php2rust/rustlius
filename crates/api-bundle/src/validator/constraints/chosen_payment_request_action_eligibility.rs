//! `ChosenPaymentRequestActionEligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChosenPaymentRequestActionEligibility.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenPaymentRequestActionEligibility";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $notAvailable = 'sylius.payment_request.action_not_available'")
        .property("string $notExist = 'sylius.payment_method.not_exist'")
        .property("string $notAllowed = 'sylius.payment_request.action_not_allowed'")
        .property("string $notAvailableMessage")
        .property("string $notExistMessage")
        .property("string $notAllowedMessage")
        .method(
            "__construct(\
                 ?array $options = null, string $notAvailableMessage = \
                 'sylius.payment_request.action_not_available', string $notExistMessage = \
                 'sylius.payment_method.not_exist', string $notAllowedMessage = \
                 'sylius.payment_request.action_not_allowed', ?string $notAvailable = null, \
                 ?string $notExist = null, ?string $notAllowed = null, ?array $groups = null, \
                 mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `__construct()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("notAvailableMessage", args[1].clone())?;
    this.set("notExistMessage", args[2].clone())?;
    this.set("notAllowedMessage", args[3].clone())?;
    let options = &args[0];
    let mut not_available = args[4].clone();
    let mut not_exist = args[5].clone();
    let mut not_allowed = args[6].clone();
    let mut groups = args[7].clone();
    let mut payload = args[8].clone();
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
            "notAvailableMessage",
            match options.item(&Value::from("notAvailableMessage"))? {
                Value::Null => this.get("notAvailableMessage")?,
                value => value,
            },
        )?;
        this.set(
            "notExistMessage",
            match options.item(&Value::from("notExistMessage"))? {
                Value::Null => this.get("notExistMessage")?,
                value => value,
            },
        )?;
        this.set(
            "notAllowedMessage",
            match options.item(&Value::from("notAllowedMessage"))? {
                Value::Null => this.get("notAllowedMessage")?,
                value => value,
            },
        )?;
        if not_available.is_null() {
            not_available = match options.item(&Value::from("notAvailable"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
        if not_exist.is_null() {
            not_exist = match options.item(&Value::from("notExist"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
        if not_allowed.is_null() {
            not_allowed = match options.item(&Value::from("notAllowed"))? {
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
    if !not_available.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/api-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"notAvailable\" option of the \"%s\" constraint is deprecated and will \
                 be removed in Sylius 3.0, use \"notAvailableMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set("notAvailableMessage", not_available)?;
    }
    if !not_exist.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/api-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"notExist\" option of the \"%s\" constraint is deprecated and will be \
                 removed in Sylius 3.0, use \"notExistMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set("notExistMessage", not_exist)?;
    }
    if !not_allowed.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/api-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"notAllowed\" option of the \"%s\" constraint is deprecated and will be \
                 removed in Sylius 3.0, use \"notAllowedMessage\" instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set("notAllowedMessage", not_allowed)?;
    }
    this.call_of(
        r"Symfony\Component\Validator\Constraint",
        "__construct",
        &[&Value::Null, &groups, &payload],
    )?;
    this.set("notAvailable", this.get("notAvailableMessage")?)?;
    this.set("notExist", this.get("notExistMessage")?)?;
    this.set("notAllowed", this.get("notAllowedMessage")?)?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_api_chosen_payment_request_action_eligibility".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("class".into())
}
