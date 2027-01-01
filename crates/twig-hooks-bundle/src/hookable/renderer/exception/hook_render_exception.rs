//! `HookRenderException`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/Exception/HookRenderException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Renderer\Exception\HookRenderException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Error\RuntimeError")
        .import(&["Throwable", r"Twig\Source"])
        .method(
            "__construct(\
                 string $message, ?int $lineno = null, ?Source $source = null, ?Throwable \
                 $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let mut lineno = args[1].clone();
    let mut source = args[2].clone();
    let previous = &args[3];
    if lineno.is_null() {
        lineno = match match previous.clone() {
            Value::Null => Value::Null,
            object => object.call("getLine", &[])?,
        } {
            Value::Null => Value::from(-1),
            value => value,
        };
    }
    if source.is_null() {
        source = if previous.is_a(r"Twig\Error\Error") {
            previous.call("getSourceContext", &[])?
        } else {
            Value::Null
        };
    }
    this.call_of(
        r"Twig\Error\RuntimeError",
        "__construct",
        &[message, &lineno, &source, previous],
    )?;
    Ok(Value::Null)
}
