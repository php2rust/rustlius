//! `UniqueWithinCollectionConstraint`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Validator/Constraints/UniqueWithinCollectionConstraint.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Validator\Constraints\UniqueWithinCollectionConstraint";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $message = 'This code must be unique within this collection.'")
        .property("string $attributePath = 'code'")
        .method(
            "__construct(\
                 ?array $options = null, string $message = 'This code must be unique within \
                 this collection.', string $attributePath = 'code', ?array $groups = null, \
                 mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let mut message = args[1].clone();
    let mut attribute_path = args[2].clone();
    let mut groups = args[3].clone();
    let mut payload = args[4].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/resource-bundle"),
            &Value::from("1.14"),
            &Value::from(
                "Passing an array of options to configure the \"%s\" constraint is deprecated \
                 and will be removed in 2.0, use named arguments instead.",
            ),
            &php::class_of(this),
        ])?;
        message = match options.item(&Value::from("message"))? {
            Value::Null => message.clone(),
            value => value,
        };
        attribute_path = match options.item(&Value::from("attributePath"))? {
            Value::Null => attribute_path.clone(),
            value => value,
        };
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
    this.set("message", message.clone())?;
    this.set("attributePath", attribute_path.clone())?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ResourceBundle\Validator\UniqueWithinCollectionConstraintValidator".into())
}
