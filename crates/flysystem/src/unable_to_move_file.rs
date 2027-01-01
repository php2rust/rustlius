//! `UnableToMoveFile`.
//!
//! Upstream: league/flysystem/src/UnableToMoveFile.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToMoveFile";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[
            r"League\Flysystem\FilesystemOperationFailed",
            r"League\Flysystem\FilesystemException",
        ])
        .import(&["Throwable"])
        .property("private $source")
        .property("private $destination")
        .method(
            "static sourceAndDestinationAreTheSame(\
                 string $source, string $destination): UnableToMoveFile",
            source_and_destination_are_the_same,
        )
        .getter("source(): string", "source")
        .getter("destination(): string", "destination")
        .method(
            "static fromLocationTo(\
                 string $sourcePath, string $destinationPath, ?Throwable $previous = null): \
                 UnableToMoveFile",
            from_location_to,
        )
        .method(
            "static because(\
                 string $reason, string $sourcePath, string $destinationPath): \
                 UnableToMoveFile",
            because,
        )
        .method("operation(): string", operation)
        .register();
}

/// `sourceAndDestinationAreTheSame()`.
fn source_and_destination_are_the_same(_: &Value, args: &[Value]) -> Outcome {
    let source = &args[0];
    let destination = &args[1];
    call_static(
        r"League\Flysystem\UnableToMoveFile",
        "because",
        &[
            &Value::from("Source and destination are the same"),
            source,
            destination,
        ],
    )
}

/// `fromLocationTo()`.
fn from_location_to(_: &Value, args: &[Value]) -> Outcome {
    let source_path = &args[0];
    let destination_path = &args[1];
    let previous = &args[2];
    let message = match match previous.clone() {
        Value::Null => Value::Null,
        object => object.call("getMessage", &[])?,
    } {
        Value::Null => php::concat(&[
            &Value::from("Unable to move file from "),
            source_path,
            &Value::from(" to "),
            destination_path,
        ])?,
        value => value,
    };
    let e = construct(CLASS, &[&message, &Value::from(0), previous])?;
    e.set("source", source_path.clone())?;
    e.set("destination", destination_path.clone())?;
    Ok(e)
}

/// `because()`.
fn because(_: &Value, args: &[Value]) -> Outcome {
    let reason = &args[0];
    let source_path = &args[1];
    let destination_path = &args[2];
    let message = php::concat(&[
        &Value::from("Unable to move file from "),
        source_path,
        &Value::from(" to "),
        destination_path,
        &Value::from(", because "),
        reason,
    ])?;
    let e = construct(CLASS, &[&message])?;
    e.set("source", source_path.clone())?;
    e.set("destination", destination_path.clone())?;
    Ok(e)
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("MOVE".into())
}
