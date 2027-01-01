//! `UnableToCreateDirectory`.
//!
//! Upstream: league/flysystem/src/UnableToCreateDirectory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToCreateDirectory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[
            r"League\Flysystem\FilesystemOperationFailed",
            r"League\Flysystem\FilesystemException",
        ])
        .import(&["Throwable"])
        .property("private string $location")
        .property("private string $reason = ''")
        .method(
            "static atLocation(\
                 string $dirname, string $errorMessage = '', ?Throwable $previous = null): \
                 UnableToCreateDirectory",
            at_location,
        )
        .method(
            "static dueToFailure(string $dirname, Throwable $previous): UnableToCreateDirectory",
            due_to_failure,
        )
        .method("operation(): string", operation)
        .getter("reason(): string", "reason")
        .getter("location(): string", "location")
        .register();
}

/// `atLocation()`.
fn at_location(_: &Value, args: &[Value]) -> Outcome {
    let dirname = &args[0];
    let error_message = &args[1];
    let previous = &args[2];
    let message = php::concat(&[
        &Value::from("Unable to create a directory at "),
        dirname,
        &Value::from(". "),
        error_message,
    ])?;
    let e = construct(
        CLASS,
        &[&php::rtrim(&[&message])?, &Value::from(0), previous],
    )?;
    e.set("location", dirname.clone())?;
    e.set("reason", error_message.clone())?;
    Ok(e)
}

/// `dueToFailure()`.
fn due_to_failure(_: &Value, args: &[Value]) -> Outcome {
    let dirname = &args[0];
    let previous = &args[1];
    let reason = if previous.is_a(r"League\Flysystem\UnableToCreateDirectory") {
        previous.call("reason", &[])?
    } else {
        "".into()
    };
    let message = php::concat(&[
        &Value::from("Unable to create a directory at "),
        dirname,
        &Value::from(". "),
        &reason,
    ])?;
    let e = construct(
        CLASS,
        &[&php::rtrim(&[&message])?, &Value::from(0), previous],
    )?;
    e.set("location", dirname.clone())?;
    e.set(
        "reason",
        match reason.clone() {
            value if value.is_truthy() => value,
            _ => message.clone(),
        },
    )?;
    Ok(e)
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("CREATE_DIRECTORY".into())
}
