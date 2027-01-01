//! `UnableToReadFile`.
//!
//! Upstream: league/flysystem/src/UnableToReadFile.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToReadFile";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[
            r"League\Flysystem\FilesystemOperationFailed",
            r"League\Flysystem\FilesystemException",
        ])
        .import(&["Throwable"])
        .property("private $location = ''")
        .property("private $reason = ''")
        .method(
            "static fromLocation(\
                 string $location, string $reason = '', ?Throwable $previous = null): \
                 UnableToReadFile",
            from_location,
        )
        .method("operation(): string", operation)
        .getter("reason(): string", "reason")
        .getter("location(): string", "location")
        .register();
}

/// `fromLocation()`.
fn from_location(_: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let reason = &args[1];
    let previous = &args[2];
    let e = construct(
        CLASS,
        &[
            &php::rtrim(&[&php::concat(&[
                &Value::from("Unable to read file from location: "),
                location,
                &Value::from(". "),
                reason,
            ])?])?,
            &Value::from(0),
            previous,
        ],
    )?;
    e.set("location", location.clone())?;
    e.set("reason", reason.clone())?;
    Ok(e)
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("READ".into())
}
