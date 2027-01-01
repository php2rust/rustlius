//! `ChannelCodeCollectionValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/ChannelCodeCollectionValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\ChannelCodeCollectionValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelsAwareInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Symfony\Component\PropertyAccess\PropertyAccessorInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private array $channelsCache = []")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private PropertyAccessorInterface $propertyAccessor")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, PropertyAccessorInterface \
                 $propertyAccessor)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private validateInChannelCollection(\
                 array $value, array $channels, ChannelCodeCollection $constraint): void",
            validate_in_channel_collection,
        )
        .method(
            "private getAllChannelsCodes(): array",
            get_all_channels_codes,
        )
        .method(
            "private getApplicableChannels(\
                 ChannelsAwareInterface $channelsAware, array $value): array",
            get_applicable_channels,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("propertyAccessor", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !constraint.is_a(r"Sylius\Bundle\CoreBundle\Validator\Constraints\ChannelCodeCollection") {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedTypeException",
            &[
                constraint,
                &Value::from(
                    r"Sylius\Bundle\CoreBundle\Validator\Constraints\ChannelCodeCollection",
                ),
            ],
        )?);
    }
    if !php::is_array(&[value])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\UnexpectedValueException",
            &[value, &Value::from("array")],
        )?);
    }
    if constraint.get("validateAgainstAllChannels")?.is_truthy() {
        this.call(
            "validateInChannelCollection",
            &[
                value,
                &php::array_keys(&[&this.call("getAllChannelsCodes", &[])?])?,
                constraint,
            ],
        )?;
        return Ok(Value::Null);
    }
    let mut object = this.get("context")?.call("getObject", &[])?;
    if !constraint.get("channelAwarePropertyPath")?.is_null() {
        object = this.get("propertyAccessor")?.call(
            "getValue",
            &[&object, &constraint.get("channelAwarePropertyPath")?],
        )?;
    }
    if !object.is_a(r"Sylius\Component\Channel\Model\ChannelsAwareInterface") {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "The validated object needs to implement the %s interface when option \
                 `validateAgainstAllChannels` is set to false.",
                ),
                &Value::from(r"Sylius\Component\Channel\Model\ChannelsAwareInterface"),
            ])?],
        )?);
    }
    let channel_codes = this.call("getApplicableChannels", &[&object, value])?;
    this.call(
        "validateInChannelCollection",
        &[value, &channel_codes, constraint],
    )?;
    Ok(Value::Null)
}

/// `validateInChannelCollection()`.
fn validate_in_channel_collection(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let channels = &args[1];
    let constraint = &args[2];
    let existing_channels = this.call("getAllChannelsCodes", &[])?;
    let mut fields = Value::from(PhpArray::new());
    for (_, channel) in channels.pairs()? {
        if !existing_channels.has_item(&channel)? {
            this.get("context")?
                .call(
                    "buildViolation",
                    &[&constraint.get("invalidChannelMessage")?],
                )?
                .call(
                    "setParameter",
                    &[&Value::from("{{ channel_code }}"), &channel],
                )?
                .call("addViolation", &[])?;
            continue;
        }
        php::assign(
            &mut fields,
            &[Some(channel.clone())],
            constraint.get("constraints")?,
        )?;
    }
    if same(&Value::from(PhpArray::new()), &fields) {
        return Ok(Value::Null);
    }
    let collection = construct(
        r"Symfony\Component\Validator\Constraints\Collection",
        &[
            &fields,
            &constraint.get("groups")?,
            &constraint.get("payload")?,
            &constraint.get("allowExtraFields")?,
            &constraint.get("allowMissingFields")?,
            &constraint.get("extraFieldsMessage")?,
            &constraint.get("missingFieldsMessage")?,
        ],
    )?;
    let validator = this
        .get("context")?
        .call("getValidator", &[])?
        .call("inContext", &[&this.get("context")?])?;
    validator.call(
        "validate",
        &[value, &collection, &constraint.get("groups")?],
    )?;
    Ok(Value::Null)
}

/// `getAllChannelsCodes()`.
fn get_all_channels_codes(this: &Value, _: &[Value]) -> Outcome {
    if !same(&Value::from(PhpArray::new()), &this.get("channelsCache")?) {
        return this.get("channelsCache");
    }
    let channels_data = this
        .get("channelRepository")?
        .call("findAllWithBasicData", &[])?;
    this.set(
        "channelsCache",
        php::array_flip(&[&php::array_column(&[&channels_data, &Value::from("code")])?])?,
    )?;
    this.get("channelsCache")
}

/// `getApplicableChannels()`.
fn get_applicable_channels(_: &Value, args: &[Value]) -> Outcome {
    let channels_aware = &args[0];
    let value = &args[1];
    let channel_codes = channels_aware
        .call("getChannels", &[])?
        .call(
            "map",
            &[&php::closure(move |args| {
                let channel = &args[0];
                php::strval(&channel.call("getCode", &[])?)
            })],
        )?
        .call("toArray", &[])?;
    php::array_unique(&[&php::array_merge(&[
        &channel_codes,
        &php::array_keys(&[value])?,
    ])?])
}
