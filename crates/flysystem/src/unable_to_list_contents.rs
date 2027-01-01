//! `UnableToListContents`.
//!
//! Upstream: league/flysystem/src/UnableToListContents.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToListContents";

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
            "static atLocation(\
                 string $location, bool $deep, Throwable $previous): UnableToListContents",
            at_location,
        )
        .method("operation(): string", operation)
        .register();
}

/// `atLocation()`.
fn at_location(_: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let deep = &args[1];
    let previous = &args[2];
    let message = php::concat(&[
        &php::concat(&[
            &Value::from("Unable to list contents for '"),
            location,
            &Value::from("', "),
        ])?,
        &if deep.is_truthy() {
            "deep".into()
        } else {
            "shallow".into()
        },
        &Value::from(" listing\n\n"),
        &Value::from("Reason: "),
        &previous.call("getMessage", &[])?,
    ])?;
    construct(
        r"League\Flysystem\UnableToListContents",
        &[&message, &Value::from(0), previous],
    )
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("LIST_CONTENTS".into())
}
