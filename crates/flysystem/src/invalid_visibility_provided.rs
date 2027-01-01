//! `InvalidVisibilityProvided`.
//!
//! Upstream: league/flysystem/src/InvalidVisibilityProvided.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\InvalidVisibilityProvided";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .implements(&[r"League\Flysystem\FilesystemException"])
        .method(
            "static withVisibility(\
                 string $visibility, string $expectedMessage): InvalidVisibilityProvided",
            with_visibility,
        )
        .register();
}

/// `withVisibility()`.
fn with_visibility(_: &Value, args: &[Value]) -> Outcome {
    let visibility = &args[0];
    let expected_message = &args[1];
    let provided = php::var_export(&[visibility, &Value::from(true)])?;
    let message = php::concat(&[
        &Value::from("Invalid visibility provided. Expected "),
        expected_message,
        &Value::from(", received "),
        &provided,
    ])?;
    Err(php::exception(
        r"League\Flysystem\InvalidVisibilityProvided",
        &[&message],
    )?)
}
