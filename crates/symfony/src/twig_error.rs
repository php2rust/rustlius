//! The errors of Twig, which an exception of the shop can extend.
//!
//! Upstream: twig/twig src/Error/Error.php

use php_class::prelude::*;

/// The name of the class.
const CLASS: &str = r"Twig\Error\Error";

/// Registers the classes.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .import(&["Throwable", r"Twig\Source"])
        .property("private string $rawMessage = ''")
        .property("private int $lineno = -1")
        .property("private ?object $source = null")
        .method(
            "__construct(string $message, int $lineno = -1, \
             ?Source $source = null, ?Throwable $previous = null)",
            constructor,
        )
        .getter("getRawMessage(): string", "rawMessage")
        .getter("getTemplateLine(): int", "lineno")
        .getter("getSourceContext(): ?Source", "source")
        .method("setSourceContext($source = null): void", |this, args| {
            this.set("source", args[0].clone())?;
            update_message(this)
        })
        .register();
    for class in [
        r"Twig\Error\LoaderError",
        r"Twig\Error\RuntimeError",
        r"Twig\Error\SyntaxError",
    ] {
        Class::new(class).extends(CLASS).register();
    }
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.call_of(
        "Exception",
        "__construct",
        &[&"".into(), &0.into(), &args[3]],
    )?;
    this.set("rawMessage", args[0].clone())?;
    this.set("lineno", args[1].clone())?;
    this.set("source", args[2].clone())?;
    update_message(this)
}

/// `updateRepr()`: the message with the name of the template and the line.
fn update_message(this: &Value) -> Outcome {
    let raw = this.get("rawMessage")?.text()?;
    let (message, end) = match raw.char_indices().next_back() {
        Some((at, '.' | '?')) => raw.split_at(at),
        _ => (raw.as_str(), ""),
    };
    let mut message = message.to_owned();
    let source = this.get("source")?;
    if !source.is_null() {
        let name = source.call("getName", &[])?.text()?;
        if !name.is_empty() {
            message.push_str(&format!(" in \"{name}\""));
        }
    }
    let line = this.get("lineno")?.int();
    if line > 0 {
        message.push_str(&format!(" at line {line}"));
    }
    message.push_str(end);
    this.set("message", message.as_str())?;
    Ok(Value::Null)
}
