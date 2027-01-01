//! `RandomnessGenerator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Generator/RandomnessGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Generator\RandomnessGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Generator\RandomnessGeneratorInterface"])
        .property("private string $uriSafeAlphabet")
        .property("private string $digits")
        .method("__construct()", constructor)
        .method(
            "generateUriSafeString(int $length): string",
            generate_uri_safe_string,
        )
        .method("generateNumeric(int $length): string", generate_numeric)
        .method("generateInt(int $min, int $max): int", generate_int)
        .method(
            "private generateStringOfLength(int $length, string $alphabet): string",
            generate_string_of_length,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "digits",
        php::implode(&[&php::range(&[&Value::from(0), &Value::from(9)])?])?,
    )?;
    this.set(
        "uriSafeAlphabet",
        php::concat(&[
            &php::implode(&[&php::range(&[&Value::from(0), &Value::from(9)])?])?,
            &php::implode(&[&php::range(&[&Value::from("a"), &Value::from("z")])?])?,
            &php::implode(&[&php::range(&[&Value::from("A"), &Value::from("Z")])?])?,
            &php::implode(&[&Value::from(php_array!["-", "_", "~"])])?,
        ])?,
    )?;
    Ok(Value::Null)
}

/// `generateUriSafeString()`.
fn generate_uri_safe_string(this: &Value, args: &[Value]) -> Outcome {
    let length = &args[0];
    this.call(
        "generateStringOfLength",
        &[length, &this.get("uriSafeAlphabet")?],
    )
}

/// `generateNumeric()`.
fn generate_numeric(this: &Value, args: &[Value]) -> Outcome {
    let length = &args[0];
    this.call("generateStringOfLength", &[length, &this.get("digits")?])
}

/// `generateInt()`.
fn generate_int(_: &Value, args: &[Value]) -> Outcome {
    let min = &args[0];
    let max = &args[1];
    php::random_int(&[min, max])
}

/// `generateStringOfLength()`.
fn generate_string_of_length(_: &Value, args: &[Value]) -> Outcome {
    let length = &args[0];
    let alphabet = &args[1];
    let alphabet_max_index = ops::sub(&php::strlen(&[alphabet])?, &Value::from(1))?;
    assert::greater_than_eq(&[&alphabet_max_index, &Value::from(1)])?;
    let mut random_string = "".into();
    {
        let mut i = Value::from(0);
        while ops::less(&i, length) {
            let index = php::random_int(&[&Value::from(0), &alphabet_max_index])?;
            random_string = php::concat(&[&random_string, &alphabet.item(&index)?])?;
            i = ops::add(&i, &Value::from(1))?;
        }
    }
    Ok(random_string)
}
