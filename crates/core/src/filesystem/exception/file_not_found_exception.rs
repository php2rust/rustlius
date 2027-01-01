//! `FileNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Filesystem/Exception/FileNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Filesystem\Exception\FileNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Exception"])
        .method(
            "__construct(string $fileLocation, ?Exception $previousException = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let file_location = &args[0];
    let previous_exception = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &php::sprintf(&[
                &Value::from("File \"%s\" could not be found."),
                file_location,
            ])?,
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}
