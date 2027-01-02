//! `Webmozart\Assert\Assert`: the assertions that the code uses.
//!
//! Upstream: webmozart/assert src/Assert.php

use php2rs_compatibility_tools::value::{Thrown, Value, ops};

use crate::{Outcome, Php, loose, php, value};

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

/// `isInstanceOfAny($value, $classes, $message)`.
pub fn is_instance_of_any(arguments: &[&Value]) -> Outcome<()> {
    let mut classes = Vec::new();
    for (_, class) in arguments[1].pairs()? {
        classes.push(class.text()?);
    }
    if classes.iter().any(|class| arguments[0].is_a(class)) {
        return Ok(());
    }
    Err(report(
        arguments.get(2).copied(),
        "Expected an instance of any of %2$s. Got: %s",
        type_of(arguments[0]),
        classes
            .iter()
            .map(|class| format!("\"{class}\""))
            .collect::<Vec<_>>()
            .join(", "),
    ))
}

/// `object($value, $message)`.
pub fn object(arguments: &[&Value]) -> Outcome<()> {
    if arguments[0].as_object().is_some() {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected an object. Got: %s",
        type_of(arguments[0]),
        String::new(),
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

/// `notEmpty($value, $message)`.
pub fn not_empty(arguments: &[&Value]) -> Outcome<()> {
    if arguments[0].is_truthy() {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected a non-empty value. Got: %s",
        text_of(arguments[0])?,
        String::new(),
    ))
}

/// `true($value, $message)`.
pub fn is_true(arguments: &[&Value]) -> Outcome<()> {
    is_bool(arguments, true)
}

/// `false($value, $message)`.
pub fn is_false(arguments: &[&Value]) -> Outcome<()> {
    is_bool(arguments, false)
}

fn is_bool(arguments: &[&Value], expected: bool) -> Outcome<()> {
    if matches!(arguments[0], Value::Bool(value) if *value == expected) {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        &format!("Expected a value to be {expected}. Got: %s"),
        text_of(arguments[0])?,
        String::new(),
    ))
}

/// `notNull($value, $message)` of each element.
pub fn all_not_null(arguments: &[&Value]) -> Outcome<()> {
    for (_, value) in arguments[0].pairs()? {
        check(
            !value.is_null(),
            "Expected a value other than null.",
            &value,
            &[],
            arguments.get(1),
        )?;
    }
    Ok(())
}

/// `integer($value, $message)`.
pub fn integer(arguments: &[&Value]) -> Outcome<()> {
    if matches!(arguments[0], Value::Int(_)) {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected an integer. Got: %s",
        type_of(arguments[0]),
        String::new(),
    ))
}

/// `integer($value, $message)` of each element.
pub fn all_integer(arguments: &[&Value]) -> Outcome<()> {
    for (_, value) in arguments[0].pairs()? {
        let mut each = arguments.to_vec();
        each[0] = &value;
        integer(&each)?;
    }
    Ok(())
}

/// `isArray($value, $message)`.
pub fn is_array(arguments: &[&Value]) -> Outcome<()> {
    if matches!(arguments[0], Value::Array(_)) {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected an array. Got: %s",
        type_of(arguments[0]),
        String::new(),
    ))
}

/// `nullOrIsArray($value, $message)`.
pub fn null_or_is_array(arguments: &[&Value]) -> Outcome<()> {
    if arguments[0].is_null() {
        return Ok(());
    }
    is_array(arguments)
}

/// `keyExists($array, $key, $message)`.
pub fn key_exists(arguments: &[&Value]) -> Outcome<()> {
    let [array, key] = [arguments[0], arguments[1]];
    check(
        php::array_key_exists(&[key, array])?.is_truthy(),
        "Expected the key %s to exist.",
        key,
        &[],
        arguments.get(2),
    )
}

/// `eq($value, $expect, $message)`.
pub fn eq(arguments: &[&Value]) -> Outcome<()> {
    let [value, expect] = [arguments[0], arguments[1]];
    check(
        loose(value, expect),
        "Expected a value equal to %2$s. Got: %s",
        value,
        &[expect],
        arguments.get(2),
    )
}

/// `notEq($value, $expect, $message)`.
pub fn not_eq(arguments: &[&Value]) -> Outcome<()> {
    let [value, expect] = [arguments[0], arguments[1]];
    check(
        !loose(value, expect),
        "Expected a different value than %s.",
        expect,
        &[],
        arguments.get(2),
    )
}

/// `notSame($value, $expect, $message)`.
pub fn not_same(arguments: &[&Value]) -> Outcome<()> {
    let [value, expect] = [arguments[0], arguments[1]];
    check(
        !value::same(value, expect),
        "Expected a value not identical to %s.",
        expect,
        &[],
        arguments.get(2),
    )
}

/// `greaterThan($value, $limit, $message)`.
pub fn greater_than(arguments: &[&Value]) -> Outcome<()> {
    let [value, limit] = [arguments[0], arguments[1]];
    check(
        ops::less(limit, value),
        "Expected a value greater than %2$s. Got: %s",
        value,
        &[limit],
        arguments.get(2),
    )
}

/// `greaterThanEq($value, $limit, $message)`.
pub fn greater_than_eq(arguments: &[&Value]) -> Outcome<()> {
    let [value, limit] = [arguments[0], arguments[1]];
    check(
        !ops::less(value, limit),
        "Expected a value greater than or equal to %2$s. Got: %s",
        value,
        &[limit],
        arguments.get(2),
    )
}

/// `lessThanEq($value, $limit, $message)`.
pub fn less_than_eq(arguments: &[&Value]) -> Outcome<()> {
    let [value, limit] = [arguments[0], arguments[1]];
    check(
        !ops::less(limit, value),
        "Expected a value less than or equal to %2$s. Got: %s",
        value,
        &[limit],
        arguments.get(2),
    )
}

/// `nullOrRange($value, $min, $max, $message)`.
pub fn null_or_range(arguments: &[&Value]) -> Outcome<()> {
    let [value, min, max] = [arguments[0], arguments[1], arguments[2]];
    check(
        value.is_null() || !ops::less(value, min) && !ops::less(max, value),
        "Expected a value between %2$s and %3$s. Got: %s",
        value,
        &[min, max],
        arguments.get(3),
    )
}

/// The error with `value` and then `limits` in its message, if `holds` is
/// false.
fn check(
    holds: bool,
    default: &str,
    value: &Value,
    limits: &[&Value],
    message: Option<&&Value>,
) -> Outcome<()> {
    if holds {
        return Ok(());
    }
    let format = message
        .filter(|message| message.is_truthy())
        .map_or_else(|| default.into(), |message| (*message).clone());
    let mut parts = vec![format, text_of(value)?.into()];
    for limit in limits {
        parts.push(text_of(limit)?.into());
    }
    let text = php::sprintf(&parts.iter().collect::<Vec<_>>())?;
    Err(Thrown::new(
        r"Webmozart\Assert\InvalidArgumentException",
        ops::to_string(&text)?,
        0,
    ))
}

/// `isCallable($value, $message)`.
pub fn is_callable(arguments: &[&Value]) -> Outcome<()> {
    if php::is_callable(&arguments[..1])?.is_truthy() {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected a callable. Got: %s",
        type_of(arguments[0]),
        String::new(),
    ))
}

/// `isIterable($value, $message)`.
pub fn is_iterable(arguments: &[&Value]) -> Outcome<()> {
    if php::is_iterable(&arguments[..1])?.is_truthy() {
        return Ok(());
    }
    Err(report(
        arguments.get(1).copied(),
        "Expected an iterable. Got: %s",
        type_of(arguments[0]),
        String::new(),
    ))
}

/// `notFalse($value, $message)`.
pub fn not_false(arguments: &[&Value]) -> Outcome<()> {
    if !matches!(arguments[0], Value::Bool(false)) {
        return Ok(());
    }
    let message = match arguments.get(1) {
        Some(message) if message.is_truthy() => ops::to_string(message)?,
        _ => "Expected a value other than false.".into(),
    };
    Err(Thrown::new(
        r"Webmozart\Assert\InvalidArgumentException",
        message,
        0,
    ))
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
    if values
        .iter()
        .any(|(_, value)| value::same(value, arguments[0]))
    {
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
pub fn string_not_empty(arguments: &[&Value]) -> Outcome<()> {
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
pub fn class_exists(arguments: &[&Value]) -> Outcome<()> {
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

/// `same($value, $expect, $message)`.
pub fn same(arguments: &[&Value]) -> Outcome<()> {
    if value::same(arguments[0], arguments[1]) {
        return Ok(());
    }
    Err(report(
        arguments.get(2).copied(),
        "Expected a value identical to %2$s. Got: %s",
        text_of(arguments[0])?,
        text_of(arguments[1])?,
    ))
}

/// `nullOrString($value, $message)`.
pub fn null_or_string(arguments: &[&Value]) -> Outcome<()> {
    if arguments[0].is_null() {
        return Ok(());
    }
    string(arguments)
}

/// `allString($values, $message)`.
pub fn all_string(arguments: &[&Value]) -> Outcome<()> {
    all(arguments, string)
}

/// `methodExists($classOrObject, $method, $message)`.
pub fn method_exists(arguments: &[&Value]) -> Outcome<()> {
    if php::method_exists(&[arguments[0], arguments[1]])?.is_truthy() {
        return Ok(());
    }
    Err(report(
        arguments.get(2).copied(),
        "Expected the method %s to exist.",
        text_of(arguments[1])?,
        String::new(),
    ))
}
