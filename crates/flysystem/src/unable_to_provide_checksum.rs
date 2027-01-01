//! `UnableToProvideChecksum`.
//!
//! Upstream: league/flysystem/src/UnableToProvideChecksum.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToProvideChecksum";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"League\Flysystem\FilesystemException"])
        .import(&["Throwable"])
        .method(
            "__construct(string $reason, string $path, ?Throwable $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let reason = &args[0];
    let path = &args[1];
    let previous = &args[2];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &php::concat(&[
                &Value::from("Unable to get checksum for "),
                path,
                &Value::from(": "),
                reason,
            ])?,
            &Value::from(0),
            previous,
        ],
    )?;
    Ok(Value::Null)
}
