//! `UpdateHandlingException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/UpdateHandlingException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\UpdateHandlingException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\Exception")
        .property("protected string $flash")
        .property("protected int $apiResponseCode")
        .method(
            "__construct(\
                 string $message = 'Ups, something went wrong during updating a resource, \
                 please try again.', string $flash = 'something_went_wrong_error', int \
                 $apiResponseCode = 400, int $code = 0, ?\\Exception $previous = null)",
            constructor,
        )
        .getter("getFlash(): string", "flash")
        .getter("getApiResponseCode(): int", "apiResponseCode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let flash = &args[1];
    let api_response_code = &args[2];
    let code = &args[3];
    let previous = &args[4];
    this.call_of(
        r"Sylius\Resource\Exception\Exception",
        "__construct",
        &[message, code, previous],
    )?;
    this.set("flash", flash.clone())?;
    this.set("apiResponseCode", api_response_code.clone())?;
    Ok(Value::Null)
}
