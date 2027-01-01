//! `ChannelCodeCollection`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ChannelCodeCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\ChannelCodeCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("?string $extraFieldsMessage")
        .property("?string $missingFieldsMessage")
        .property("string $invalidChannelMessage")
        .property("array $constraints")
        .property("bool $allowExtraFields")
        .property("bool $allowMissingFields")
        .property("?string $channelAwarePropertyPath")
        .property("bool $validateAgainstAllChannels")
        .method(
            "__construct(\
                 ?array $options = null, ?string $extraFieldsMessage = null, ?string \
                 $missingFieldsMessage = null, string $invalidChannelMessage = \
                 'sylius.channel_code_collection.invalid_channel', array $constraints = [], \
                 bool $allowExtraFields = false, bool $allowMissingFields = false, ?string \
                 $channelAwarePropertyPath = null, bool $validateAgainstAllChannels = false, \
                 ?array $groups = null, mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("extraFieldsMessage", args[1].clone())?;
    this.set("missingFieldsMessage", args[2].clone())?;
    this.set("invalidChannelMessage", args[3].clone())?;
    this.set("constraints", args[4].clone())?;
    this.set("allowExtraFields", args[5].clone())?;
    this.set("allowMissingFields", args[6].clone())?;
    this.set("channelAwarePropertyPath", args[7].clone())?;
    this.set("validateAgainstAllChannels", args[8].clone())?;
    let options = &args[0];
    let mut groups = args[9].clone();
    let mut payload = args[10].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/core-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an array of options to configure the \"%s\" constraint is deprecated \
                 and will be removed in Sylius 3.0, use named arguments instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "constraints",
            match options.item(&Value::from("constraints"))? {
                Value::Null => this.get("constraints")?,
                value => value,
            },
        )?;
        this.set(
            "allowExtraFields",
            match options.item(&Value::from("allowExtraFields"))? {
                Value::Null => this.get("allowExtraFields")?,
                value => value,
            },
        )?;
        this.set(
            "allowMissingFields",
            match options.item(&Value::from("allowMissingFields"))? {
                Value::Null => this.get("allowMissingFields")?,
                value => value,
            },
        )?;
        this.set(
            "channelAwarePropertyPath",
            match options.item(&Value::from("channelAwarePropertyPath"))? {
                Value::Null => this.get("channelAwarePropertyPath")?,
                value => value,
            },
        )?;
        this.set(
            "extraFieldsMessage",
            match options.item(&Value::from("extraFieldsMessage"))? {
                Value::Null => this.get("extraFieldsMessage")?,
                value => value,
            },
        )?;
        this.set(
            "missingFieldsMessage",
            match options.item(&Value::from("missingFieldsMessage"))? {
                Value::Null => this.get("missingFieldsMessage")?,
                value => value,
            },
        )?;
        this.set(
            "invalidChannelMessage",
            match options.item(&Value::from("invalidChannelMessage"))? {
                Value::Null => this.get("invalidChannelMessage")?,
                value => value,
            },
        )?;
        this.set(
            "validateAgainstAllChannels",
            match options.item(&Value::from("validateAgainstAllChannels"))? {
                Value::Null => this.get("validateAgainstAllChannels")?,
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
    Ok("sylius_channel_code_collection".into())
}
