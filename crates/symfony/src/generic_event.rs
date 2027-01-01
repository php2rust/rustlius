//! `GenericEvent`: an event with a subject and arguments.
//!
//! Upstream: symfony/event-dispatcher GenericEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\Component\EventDispatcher\GenericEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .implements(&["ArrayAccess", "IteratorAggregate", "Traversable"])
        .property("protected mixed $subject")
        .property("protected array $arguments")
        .method(
            "__construct(mixed $subject = null, array $arguments = [])",
            constructor,
        )
        .getter("getSubject(): mixed", "subject")
        .method("getArgument(string $key): mixed", get_argument)
        .method(
            "setArgument(string $key, mixed $value): static",
            set_argument,
        )
        .getter("getArguments(): array", "arguments")
        .method("setArguments(array $args = []): static", set_arguments)
        .method("hasArgument(string $key): bool", has_argument)
        .method("offsetGet(mixed $key): mixed", |this, args| {
            this.call("getArgument", &[&args[0]])
        })
        .method("offsetSet(mixed $key, mixed $value): void", |this, args| {
            this.call("setArgument", &[&args[0], &args[1]])?;
            Ok(Value::Null)
        })
        .method("offsetUnset(mixed $key): void", |this, args| {
            this.unset_item("arguments", &args[0])?;
            Ok(Value::Null)
        })
        .method("offsetExists(mixed $key): bool", |this, args| {
            this.call("hasArgument", &[&args[0]])
        })
        .method("getIterator(): \\ArrayIterator", |this, _| {
            construct("ArrayIterator", &[&this.get("arguments")?])
        })
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("subject", args[0].clone())?;
    this.set("arguments", args[1].clone())?;
    Ok(Value::Null)
}

/// `getArgument()`.
fn get_argument(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    if this.call("hasArgument", &[key])?.is_truthy() {
        return this.get("arguments")?.item(key);
    }
    Err(php::exception(
        "InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("Argument \"%s\" not found."),
            key,
        ])?],
    )?)
}

/// `setArgument()`.
fn set_argument(this: &Value, args: &[Value]) -> Outcome {
    this.assign_item("arguments", &[Some(args[0].clone())], args[1].clone())?;
    Ok(this.clone())
}

/// `setArguments()`.
fn set_arguments(this: &Value, args: &[Value]) -> Outcome {
    this.set("arguments", args[0].clone())?;
    Ok(this.clone())
}

/// `hasArgument()`.
fn has_argument(this: &Value, args: &[Value]) -> Outcome {
    php::array_key_exists(&[&args[0], &this.get("arguments")?])
}
