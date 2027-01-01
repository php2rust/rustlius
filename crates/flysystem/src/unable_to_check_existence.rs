//! `UnableToCheckExistence`.
//!
//! Upstream: league/flysystem/src/UnableToCheckExistence.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToCheckExistence";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[
            r"League\Flysystem\FilesystemOperationFailed",
            r"League\Flysystem\FilesystemException",
        ])
        .import(&["Throwable"])
        .method(
            "__construct(string $message = '', int $code = 0, ?Throwable $previous = null)",
            constructor,
        )
        .method(
            "static forLocation(string $path, ?Throwable $exception = null): static",
            for_location,
        )
        .method("operation(): string", operation)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let code = &args[1];
    let previous = &args[2];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[message, code, previous],
    )?;
    Ok(Value::Null)
}

/// `forLocation()`.
fn for_location(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let exception = &args[1];
    construct(
        CLASS,
        &[
            &php::concat(&[&Value::from("Unable to check existence for: "), path])?,
            &Value::from(0),
            exception,
        ],
    )
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("EXISTENCE_CHECK".into())
}
