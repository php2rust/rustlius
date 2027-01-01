//! `SignedCursorEncoder`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/Cursor/SignedCursorEncoder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\Cursor\SignedCursorEncoder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\Cursor\CursorEncoderInterface"])
        .import(&[
            r"Pagerfanta\Cursor\Cursor",
            r"Pagerfanta\Cursor\CursorEncoderInterface",
        ])
        .property("private readonly CursorEncoderInterface $encoder")
        .property("private readonly string $secret")
        .method(
            "__construct(CursorEncoderInterface $encoder, string $secret)",
            constructor,
        )
        .method("encode(Cursor $cursor): string", encode)
        .method("decode(string $encoded): Cursor", decode)
        .method("private sign(string $payload): string", sign)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("encoder", args[0].clone())?;
    this.set("secret", args[1].clone())?;
    let secret = &args[1];
    if same(&Value::from(""), secret) {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&Value::from(
                "The secret for signing cursors must not be empty.",
            )],
        )?);
    }
    Ok(Value::Null)
}

/// `encode()`.
fn encode(this: &Value, args: &[Value]) -> Outcome {
    let cursor = &args[0];
    let payload = this.get("encoder")?.call("encode", &[cursor])?;
    php::concat(&[
        &payload,
        &Value::from("."),
        &this.call("sign", &[&payload])?,
    ])
}

/// `decode()`.
fn decode(this: &Value, args: &[Value]) -> Outcome {
    let encoded = &args[0];
    let position = php::strrpos(&[encoded, &Value::from(".")])?;
    if same(&Value::from(false), &position) {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidCursorException",
            &[&Value::from("The cursor is not signed.")],
        )?);
    }
    let payload = php::substr(&[encoded, &Value::from(0), &position])?;
    let signature = php::substr(&[encoded, &ops::add(&position, &Value::from(1))?])?;
    if !php::hash_equals(&[&this.call("sign", &[&payload])?, &signature])?.is_truthy() {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidCursorException",
            &[&Value::from("The cursor signature is not valid.")],
        )?);
    }
    this.get("encoder")?.call("decode", &[&payload])
}

/// `sign()`.
fn sign(this: &Value, args: &[Value]) -> Outcome {
    let payload = &args[0];
    php::rtrim(&[
        &php::strtr(&[
            &php::base64_encode(&[&php::hash_hmac(&[
                &Value::from("sha256"),
                &php::concat(&[
                    &Value::from("babdev_pagerfanta.cursor"),
                    &Value::from("|"),
                    payload,
                ])?,
                &this.get("secret")?,
                &Value::from(true),
            ])?])?,
            &Value::from("+/"),
            &Value::from("-_"),
        ])?,
        &Value::from("="),
    ])
}
