//! `Base64JsonCursorEncoder`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Cursor/Base64JsonCursorEncoder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Cursor\Base64JsonCursorEncoder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\Cursor\CursorEncoderInterface"])
        .method("encode(Cursor $cursor): string", encode)
        .method("decode(string $encoded): Cursor", decode)
        .register();
}

/// `encode()`.
fn encode(_: &Value, args: &[Value]) -> Outcome {
    let cursor = &args[0];
    let mut json = Value::Null;
    let direction = cursor.get("direction")?;
    let letter = if same(
        &direction,
        &enum_case(r"Pagerfanta\Cursor\Direction", "Next")?,
    ) {
        "n"
    } else {
        "p"
    };
    let payload = Value::from(php_array!["f" => cursor.get("fields")?, "d" => letter]);
    match php::attempt(|| {
        json = php::json_encode(&[&payload, &Value::from(4_195_648)])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["JsonException"]) => {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[
                    &php::sprintf(&[
                        &Value::from("The cursor could not be encoded: %s"),
                        &exception.call("getMessage", &[])?,
                    ])?,
                    &Value::from(0),
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    php::rtrim(&[
        &php::strtr(&[
            &php::base64_encode(&[&json])?,
            &Value::from("+/"),
            &Value::from("-_"),
        ])?,
        &Value::from("="),
    ])
}

/// `decode()`.
fn decode(_: &Value, args: &[Value]) -> Outcome {
    let encoded = &args[0];
    let mut payload = Value::Null;
    let json = php::base64_decode(&[
        &php::strtr(&[encoded, &Value::from("-_"), &Value::from("+/")])?,
        &Value::from(true),
    ])?;
    if same(&Value::from(false), &json) || same(&Value::from(""), &json) {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidCursorException",
            &[&Value::from("The cursor is not a valid Base64 string.")],
        )?);
    }
    match php::attempt(|| {
        payload = php::json_decode(&[
            &json,
            &Value::from(true),
            &Value::from(3),
            &Value::from(4_194_304),
        ])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["JsonException"]) => {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidCursorException",
                &[
                    &Value::from("The cursor is not valid JSON."),
                    &Value::from(0),
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    let is_valid = php::is_array(&[&payload])?.is_truthy()
        && same(&Value::from(2), &php::count(&[&payload])?)
        && payload.has_item(&Value::from("f"))?
        && payload.has_item(&Value::from("d"))?
        && php::is_array(&[&payload.item(&Value::from("f"))?])?.is_truthy();
    if !is_valid {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidCursorException",
            &[&Value::from("The cursor payload is malformed.")],
        )?);
    }
    let direction = {
        let subject = payload.item(&Value::from("d"))?;
        if same(&subject, &Value::from("n")) {
            enum_case(r"Pagerfanta\Cursor\Direction", "Next")?
        } else if same(&subject, &Value::from("p")) {
            enum_case(r"Pagerfanta\Cursor\Direction", "Previous")?
        } else {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidCursorException",
                &[&Value::from("The cursor direction is not valid.")],
            )?);
        }
    };
    match php::attempt(|| {
        construct(
            r"Pagerfanta\Cursor\Cursor",
            &[&payload.item(&Value::from("f"))?, &direction],
        )
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(&thrown, &[r"Pagerfanta\Exception\InvalidArgumentException"]) =>
        {
            let exception = php::caught(thrown);
            Err(php::exception(
                r"Pagerfanta\Exception\InvalidCursorException",
                &[
                    &php::sprintf(&[
                        &Value::from("The cursor fields are not valid: %s"),
                        &exception.call("getMessage", &[])?,
                    ])?,
                    &Value::from(0),
                    &exception,
                ],
            )?)
        }
        Err(thrown) => Err(thrown),
    }
}
