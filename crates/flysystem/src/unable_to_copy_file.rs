//! `UnableToCopyFile`.
//!
//! Upstream: league/flysystem/src/UnableToCopyFile.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToCopyFile";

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
        .getter("source(): string", "source")
        .getter("destination(): string", "destination")
        .method(
            "static fromLocationTo(\
                 string $sourcePath, string $destinationPath, ?Throwable $previous = null): \
                 UnableToCopyFile",
            from_location_to,
        )
        .method(
            "static sourceAndDestinationAreTheSame(\
                 string $source, string $destination): UnableToCopyFile",
            source_and_destination_are_the_same,
        )
        .method(
            "static because(\
                 string $reason, string $sourcePath, string $destinationPath): \
                 UnableToCopyFile",
            because,
        )
        .method("operation(): string", operation)
        .register();
}

/// `fromLocationTo()`.
fn from_location_to(_: &Value, args: &[Value]) -> Outcome {
    let source_path = &args[0];
    let destination_path = &args[1];
    let previous = &args[2];
    let e = construct(
        CLASS,
        &[
            &php::concat(&[
                &Value::from("Unable to copy file from "),
                source_path,
                &Value::from(" to "),
                destination_path,
            ])?,
            &Value::from(0),
            previous,
        ],
    )?;
    e.set("source", source_path.clone())?;
    e.set("destination", destination_path.clone())?;
    Ok(e)
}

/// `sourceAndDestinationAreTheSame()`.
fn source_and_destination_are_the_same(_: &Value, args: &[Value]) -> Outcome {
    let source = &args[0];
    let destination = &args[1];
    call_static(
        r"League\Flysystem\UnableToCopyFile",
        "because",
        &[
            &Value::from("Source and destination are the same"),
            source,
            destination,
        ],
    )
}

/// `because()`.
fn because(_: &Value, args: &[Value]) -> Outcome {
    let reason = &args[0];
    let source_path = &args[1];
    let destination_path = &args[2];
    let e = construct(
        CLASS,
        &[&php::concat(&[
            &Value::from("Unable to copy file from "),
            source_path,
            &Value::from(" to "),
            destination_path,
            &Value::from(", because "),
            reason,
        ])?],
    )?;
    e.set("source", source_path.clone())?;
    e.set("destination", destination_path.clone())?;
    Ok(e)
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("COPY".into())
}
