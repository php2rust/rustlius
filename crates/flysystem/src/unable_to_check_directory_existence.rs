//! `UnableToCheckDirectoryExistence`.
//!
//! Upstream: league/flysystem/src/UnableToCheckDirectoryExistence.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\UnableToCheckDirectoryExistence";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"League\Flysystem\UnableToCheckExistence")
        .method("operation(): string", operation)
        .register();
}

/// `operation()`.
fn operation(_: &Value, _: &[Value]) -> Outcome {
    Ok("DIRECTORY_EXISTS".into())
}
