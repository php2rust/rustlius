//! `NoSupportedRendererException`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/Exception/NoSupportedRendererException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\TwigHooks\Hookable\Renderer\Exception\NoSupportedRendererException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $hookName, string $hookableName, string $message = 'No supported \
                 renderer found for the hook \"%s\" and \"%s\" hookable.', int $code = 0, \
                 ?Throwable $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let hook_name = &args[0];
    let hookable_name = &args[1];
    let message = &args[2];
    let code = &args[3];
    let previous = &args[4];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &php::sprintf(&[message, hook_name, hookable_name])?,
            code,
            previous,
        ],
    )?;
    Ok(Value::Null)
}
