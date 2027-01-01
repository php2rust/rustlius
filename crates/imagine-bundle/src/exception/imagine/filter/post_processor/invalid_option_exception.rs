//! `InvalidOptionException`.
//!
//! Upstream: liip/imagine-bundle/Exception/Imagine/Filter/PostProcessor/InvalidOptionException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Liip\ImagineBundle\Exception\ExceptionInterface"])
        .method(
            "__construct(string $message, array $options = [])",
            constructor,
        )
        .method(
            "private stringifyOptions(array $options = []): string",
            stringify_options,
        )
        .method(
            "private stringifyOptionValue($value): string",
            stringify_option_value,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let options = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("Invalid post-processor configuration provided (%s) with options %s."),
            message,
            &this.call("stringifyOptions", &[options])?,
        ])?],
    )?;
    Ok(Value::Null)
}

/// `stringifyOptions()`.
fn stringify_options(this: &Value, args: &[Value]) -> Outcome {
    let mut options = args[0].clone();
    if same(&Value::from(0), &php::count(&[&options])?) {
        return Ok("[]".into());
    }
    options = php::array_map(&[
        &Value::from(php_array![this.clone(), "stringifyOptionValue"]),
        &options,
    ])?;
    let mut texts = PhpArray::new();
    for (name, option) in options.pairs()? {
        let text = php::sprintf(&[&Value::from("%s=\"%s\""), &name, &option])?;
        texts.push(text).ok();
    }
    options = Value::from(texts);
    php::sprintf(&[
        &Value::from("[%s]"),
        &php::implode(&[&Value::from(", "), &options])?,
    ])
}

/// `stringifyOptionValue()`.
fn stringify_option_value(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if php::is_scalar(&[value])?.is_truthy() {
        return Ok(value.clone());
    }
    php::json_encode(&[value])
}
