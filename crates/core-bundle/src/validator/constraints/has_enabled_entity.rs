//! `HasEnabledEntity`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/HasEnabledEntity.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasEnabledEntity";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $message")
        .property("?string $objectManager")
        .property("string $repositoryMethod")
        .property("?string $errorPath")
        .property("string $enabledPath")
        .method(
            "__construct(\
                 ?array $options = null, string $message = 'Must have at least one enabled \
                 entity', ?string $objectManager = null, string $repositoryMethod = 'findBy', \
                 ?string $errorPath = null, string $enabledPath = 'enabled', ?array $groups = \
                 null, mixed $payload = null)",
            constructor,
        )
        .method("getTargets(): string", get_targets)
        .method("validatedBy(): string", validated_by)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("message", args[1].clone())?;
    this.set("objectManager", args[2].clone())?;
    this.set("repositoryMethod", args[3].clone())?;
    this.set("errorPath", args[4].clone())?;
    this.set("enabledPath", args[5].clone())?;
    let options = &args[0];
    let mut groups = args[6].clone();
    let mut payload = args[7].clone();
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
            "objectManager",
            match options.item(&Value::from("objectManager"))? {
                Value::Null => this.get("objectManager")?,
                value => value,
            },
        )?;
        this.set(
            "message",
            match options.item(&Value::from("message"))? {
                Value::Null => this.get("message")?,
                value => value,
            },
        )?;
        this.set(
            "repositoryMethod",
            match options.item(&Value::from("repositoryMethod"))? {
                Value::Null => this.get("repositoryMethod")?,
                value => value,
            },
        )?;
        this.set(
            "errorPath",
            match options.item(&Value::from("errorPath"))? {
                Value::Null => this.get("errorPath")?,
                value => value,
            },
        )?;
        this.set(
            "enabledPath",
            match options.item(&Value::from("enabledPath"))? {
                Value::Null => this.get("enabledPath")?,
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
    Ok("sylius_has_enabled_entity".into())
}
