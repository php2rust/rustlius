//! `UnableToSetVisibility`.
//!
//! Upstream: league/flysystem/src/UnableToSetVisibility.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToSetVisibility";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[
            r"League\Flysystem\FilesystemOperationFailed",
            r"League\Flysystem\FilesystemException",
        ])
        .import(&["Throwable"])
        .property("private $location")
        .property("private $reason")
        .getter("reason(): string", "reason")
        .method(
            "static atLocation(\
                 string $filename, string $extraMessage = '', ?Throwable $previous = null): \
                 self",
            at_location,
        )
        .method("operation(): string", operation)
        .getter("location(): string", "location")
        .register();
}

/// `atLocation()`.
fn at_location(_: &Value, args: &[Value]) -> Outcome {
    let filename = &args[0];
    let extra_message = &args[1];
    let previous = &args[2];
    let message = php::concat(&[
        &Value::from("Unable to set visibility for file "),
        filename,
        &Value::from(". "),
        extra_message,
    ])?;
    let e = construct(
        CLASS,
        &[&php::rtrim(&[&message])?, &Value::from(0), previous],
    )?;
    e.set("reason", extra_message.clone())?;
    e.set("location", filename.clone())?;
    Ok(e)
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("SET_VISIBILITY".into())
}
