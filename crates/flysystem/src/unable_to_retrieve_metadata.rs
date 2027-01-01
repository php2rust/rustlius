//! `UnableToRetrieveMetadata`.
//!
//! Upstream: league/flysystem/src/UnableToRetrieveMetadata.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToRetrieveMetadata";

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
        .property("private $metadataType")
        .property("private $reason")
        .method(
            "static lastModified(\
                 string $location, string $reason = '', ?Throwable $previous = null): self",
            last_modified,
        )
        .method(
            "static visibility(\
                 string $location, string $reason = '', ?Throwable $previous = null): self",
            visibility,
        )
        .method(
            "static fileSize(\
                 string $location, string $reason = '', ?Throwable $previous = null): self",
            file_size,
        )
        .method(
            "static mimeType(\
                 string $location, string $reason = '', ?Throwable $previous = null): self",
            mime_type,
        )
        .method(
            "static create(\
                 string $location, string $type, string $reason = '', ?Throwable $previous = \
                 null): self",
            create,
        )
        .getter("reason(): string", "reason")
        .getter("location(): string", "location")
        .getter("metadataType(): string", "metadataType")
        .method("operation(): string", operation)
        .register();
}

/// `lastModified()`.
fn last_modified(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let reason = &args[1];
    let previous = &args[2];
    this.call(
        "create",
        &[location, &Value::from("last_modified"), reason, previous],
    )
}

/// `visibility()`.
fn visibility(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let reason = &args[1];
    let previous = &args[2];
    this.call(
        "create",
        &[location, &Value::from("visibility"), reason, previous],
    )
}

/// `fileSize()`.
fn file_size(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let reason = &args[1];
    let previous = &args[2];
    this.call(
        "create",
        &[location, &Value::from("file_size"), reason, previous],
    )
}

/// `mimeType()`.
fn mime_type(this: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let reason = &args[1];
    let previous = &args[2];
    this.call(
        "create",
        &[location, &Value::from("mime_type"), reason, previous],
    )
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let location = &args[0];
    let type_ = &args[1];
    let reason = &args[2];
    let previous = &args[3];
    let e = construct(
        CLASS,
        &[
            &php::concat(&[
                &Value::from("Unable to retrieve the "),
                type_,
                &Value::from(" for file at location: "),
                location,
                &Value::from(". "),
                reason,
            ])?,
            &Value::from(0),
            previous,
        ],
    )?;
    e.set("reason", reason.clone())?;
    e.set("location", location.clone())?;
    e.set("metadataType", type_.clone())?;
    Ok(e)
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("RETRIEVE_METADATA".into())
}
