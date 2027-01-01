//! `StringInflector`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Formatter/StringInflector.php

use php_class::prelude::*;
use symfony_string::{AbstractString as _, u};

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Formatter\StringInflector";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("static codeToName(string $value): string", code_to_name)
        .method("static nameToCode(string $value): string", name_to_code)
        .method(
            "static nameToProductCode(string $value): string",
            name_to_product_code,
        )
        .method("static nameToSlug(string $value): string", name_to_slug)
        .method(
            "static nameToLowercaseCode(string $value): string",
            name_to_lowercase_code,
        )
        .method(
            "static nameToUppercaseCode(string $value): string",
            name_to_uppercase_code,
        )
        .method(
            "static nameToCamelCase(string $value): string",
            name_to_camel_case,
        )
        .method("private __construct()", constructor)
        .register();
}

/// `codeToName()`.
fn code_to_name(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::ucfirst(&[&php::str_replace(&[
        &Value::from("_"),
        &Value::from(" "),
        value,
    ])?])
}

/// `nameToCode()`.
fn name_to_code(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::str_replace(&[
        &Value::from(php_array![" ", "-", "'"]),
        &Value::from("_"),
        value,
    ])
}

/// `nameToProductCode()`.
fn name_to_product_code(_: &Value, args: &[Value]) -> Outcome {
    let mut value = args[0].clone();
    value = php::str_replace(&[
        &Value::from(php_array![" ", "-", "'"]),
        &Value::from("_"),
        &value,
    ])?;
    Ok(
        match php::preg_replace(&[&Value::from(r"/[^\w-]/"), &Value::from(""), &value])? {
            Value::Null => "".into(),
            value => value,
        },
    )
}

/// `nameToSlug()`.
fn name_to_slug(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::str_replace(&[
        &Value::from(php_array!["_"]),
        &Value::from("-"),
        &this.call(
            "nameToLowercaseCode",
            &[&call_static(
                r"Behat\Transliterator\Transliterator",
                "transliterate",
                &[value],
            )?],
        )?,
    ])
}

/// `nameToLowercaseCode()`.
fn name_to_lowercase_code(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::strtolower(&[&this.call("nameToCode", &[value])?])
}

/// `nameToUppercaseCode()`.
fn name_to_uppercase_code(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::strtoupper(&[&this.call("nameToCode", &[value])?])
}

/// `nameToCamelCase()`.
fn name_to_camel_case(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let camel = u(&value.text()?)
        .camel()
        .map_err(|error| Thrown::new("InvalidArgumentException", error.to_string(), 0))?;
    Ok(camel.to_string().into())
}

/// `__construct()`.
fn constructor(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
