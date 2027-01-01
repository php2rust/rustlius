//! `Webmozart\Assert\Assert`: the assertions that the code uses.
//!
//! Upstream: webmozart/assert src/Assert.php

use php2rs_compatibility_tools::value::{Thrown, Value, ops};

use crate::{Outcome, Php, php, same};

/// `reportInvalidArgument()`. `$message` has the place of the value as its
/// first parameter, and the one of the expectation as its second.
fn report(message: Option<&Value>, default: &str, value: String, expected: String) -> Thrown {
    let format = message
        .filter(|message| message.is_truthy())
        .cloned()
        .unwrap_or_else(|| default.into());
    let text = php::sprintf(&[&format, &value.into(), &expected.into()])
        .and_then(|text| ops::to_string(&text));
    match text {
        Ok(text) => Thrown::new(r"Webmozart\Assert\InvalidArgumentException", text, 0),
        Err(thrown) => thrown,
    }
}

fn type_of(value: &Value) -> String {
    value.as_object().map_or_else(
        || value.gettype().to_owned(),
        |object| object.class().to_owned(),
    )
}

/// `valueToString()`.
fn text_of(value: &Value) -> Outcome<String> {
    Ok(match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Array(_) => "array".to_owned(),
        Value::String(text) => format!("\"{}\"", text.to_string_lossy()),
        Value::Object(object) => match value.text() {
            Ok(text) => format!("{}: \"{text}\"", object.class()),
            Err(_) => object.class().to_owned(),
        },
        value => value.text()?,
    })
}

/// `isInstanceOf($value, $class, $message)`.
pub fn is_instance_of(arguments: &[&Value]) -> Outcome<()> {
    let class = arguments[1].text()?;
    if arguments[0].is_a(&class) {
        return Ok(());
    }
    Err(report(
        arguments.get(2).copied(),
        "Expected an instance of %2$s. Got: %s",
        type_of(arguments[0]),
        class,
    ))
}

/// `nullOrIsInstanceOf($value, $class, $message)`.
pub fn null_or_is_instance_of(arguments: &[&Value]) -> Outcome<()> {
    if arguments[0].is_null() {
        return Ok(());
    }
    is_instance_of(arguments)
}

/// `allIsInstanceOf($values, $class, $message)`.
pub fn all_is_instance_of(arguments: &[&Value]) -> Outcome<()> {
    for (_, value) in arguments[0].pairs()? {
        let mut each = arguments.to_vec();
        each[0] = &value;
        is_instance_of(&each)?;
    }
    Ok(())
}

/// `string($value, $message)`.
pub fn string(arguments: &[&Value]) -> Outcome<()> {
    if matches!(arguments[0], Value::String(_)) {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected a string. Got: %s",
        type_of(arguments[0]),
        String::new(),
    ))
}

/// `notNull($value, $message)`.
pub fn not_null(arguments: &[&Value]) -> Outcome<()> {
    if !arguments[0].is_null() {
        return Ok(());
    }
    let message = match arguments.get(1) {
        Some(message) if message.is_truthy() => ops::to_string(message)?,
        _ => "Expected a value other than null.".into(),
    };
    Err(Thrown::new(
        r"Webmozart\Assert\InvalidArgumentException",
        message,
        0,
    ))
}

/// `oneOf($value, $values, $message)`.
pub fn one_of(arguments: &[&Value]) -> Outcome<()> {
    let values = arguments[1].pairs()?;
    if values.iter().any(|(_, value)| same(value, arguments[0])) {
        return Ok(());
    }
    let expected: Vec<String> = values
        .iter()
        .map(|(_, value)| text_of(value))
        .collect::<Outcome<_>>()?;
    Err(report(
        arguments.get(2).copied(),
        "Expected one of: %2$s. Got: %s",
        text_of(arguments[0])?,
        expected.join(", "),
    ))
}

/// Each element of the first argument, with the other arguments.
fn all(arguments: &[&Value], check: fn(&[&Value]) -> Outcome<()>) -> Outcome<()> {
    for (_, value) in arguments[0].pairs()? {
        let mut arguments = arguments.to_vec();
        arguments[0] = &value;
        check(&arguments)?;
    }
    Ok(())
}

/// `positiveInteger($value, $message)`.
pub fn positive_integer(arguments: &[&Value]) -> Outcome<()> {
    let Value::Int(number) = arguments[0] else {
        return Err(report(
            arguments.get(1).copied(),
            "Expected an integer. Got: %s",
            type_of(arguments[0]),
            String::new(),
        ));
    };
    if *number > 0 {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected a positive integer. Got: %s",
        number.to_string(),
        String::new(),
    ))
}

/// `stringNotEmpty($value, $message)`.
fn string_not_empty(arguments: &[&Value]) -> Outcome<()> {
    string(arguments)?;
    if !arguments[0].text()?.is_empty() {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected a different value than %2$s.",
        text_of(arguments[0])?,
        "\"\"".to_owned(),
    ))
}

/// `allStringNotEmpty($values, $message)`.
pub fn all_string_not_empty(arguments: &[&Value]) -> Outcome<()> {
    all(arguments, string_not_empty)
}

/// `classExists($value, $message)`.
fn class_exists(arguments: &[&Value]) -> Outcome<()> {
    if php::class_exists(&[arguments[0]])?.is_truthy() {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected an existing class name. Got: %s",
        text_of(arguments[0])?,
        String::new(),
    ))
}

/// `allClassExists($values, $message)`.
pub fn all_class_exists(arguments: &[&Value]) -> Outcome<()> {
    all(arguments, class_exists)
}

/// `implementsInterface($value, $interface, $message)`.
fn implements_interface(arguments: &[&Value]) -> Outcome<()> {
    if php::is_a(&[arguments[0], arguments[1], &true.into()])?.is_truthy() {
        return Ok(());
    }
    Err(report(
        arguments.get(2).copied(),
        "Expected an implementation of %2$s. Got: %s",
        text_of(arguments[0])?,
        text_of(arguments[1])?,
    ))
}

/// `allImplementsInterface($values, $interface, $message)`.
pub fn all_implements_interface(arguments: &[&Value]) -> Outcome<()> {
    all(arguments, implements_interface)
}
