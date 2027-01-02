//! `ParameterBag` for an application's own class that extends it, and for
//! code that makes one.
//!
//! Upstream: symfony/http-foundation ParameterBag.php

use php_class::prelude::*;
use symfony_http_foundation::request::Request;
use symfony_http_foundation::request_object::RequestObject;
use symfony_http_foundation::request_stack::RequestHandle;

/// The name of the class.
pub const CLASS: &str = r"Symfony\Component\HttpFoundation\ParameterBag";

/// The methods that read a value as another type. The bag of a request does
/// this work.
const READERS: [&str; 10] = [
    "getAlpha(string $key, string $default = ''): string",
    "getAlnum(string $key, string $default = ''): string",
    "getDigits(string $key, string $default = ''): string",
    "getString(string $key, string $default = ''): string",
    "getInt(string $key, int $default = 0): int",
    "getBoolean(string $key, bool $default = false): bool",
    "getEnum(string $key, string $class, ?\\BackedEnum $default = null): ?\\BackedEnum",
    "filter(\
         string $key, mixed $default = null, int $filter = 516, mixed $options = []): mixed",
    "filterCallback(\
         string $key, \\Closure $callback, mixed $default = null, int $flags = 0): mixed",
    "all(?string $key = null): array",
];

/// Registers the class.
pub fn declare() {
    let class = Class::new(CLASS)
        .implements(&["IteratorAggregate", "Countable", "Traversable"])
        .property("protected array $parameters = []")
        .setter("__construct(array $parameters = [])", "parameters")
        .method("keys(): array", |this, _| {
            php::array_keys(&[&this.get("parameters")?])
        })
        .setter("replace(array $parameters = []): void", "parameters")
        .method("add(array $parameters = []): void", |this, args| {
            let parameters = php::array_replace(&[&this.get("parameters")?, &args[0]])?;
            this.set("parameters", parameters)?;
            Ok(Value::Null)
        })
        .method("get(string $key, mixed $default = null): mixed", get)
        .method("set(string $key, mixed $value): void", |this, args| {
            this.assign_item("parameters", &[Some(args[0].clone())], args[1].clone())?;
            Ok(Value::Null)
        })
        .method("has(string $key): bool", |this, args| {
            php::array_key_exists(&[&args[0], &this.get("parameters")?])
        })
        .method("remove(string $key): void", |this, args| {
            this.unset_item("parameters", &args[0])?;
            Ok(Value::Null)
        })
        .method("getIterator(): \\ArrayIterator", |this, _| {
            construct("ArrayIterator", &[&this.get("parameters")?])
        })
        .method("count(): int", |this, _| {
            php::count(&[&this.get("parameters")?])
        });
    READERS
        .into_iter()
        .fold(class, |class, signature| {
            let name = signature.split('(').next().unwrap_or_default();
            class.method(signature, move |this, args| {
                let arguments: Vec<&Value> = args.iter().collect();
                bag_of_a_request(&this.get("parameters")?)?.call(name, &arguments)
            })
        })
        .register();
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let parameters = this.get("parameters")?;
    Ok(
        if php::array_key_exists(&[&args[0], &parameters])?.is_truthy() {
            parameters.item(&args[0])?
        } else {
            args[1].clone()
        },
    )
}

/// The attributes of a request that nobody else has, with `parameters`.
fn bag_of_a_request(parameters: &Value) -> Outcome {
    let request = RequestObject::value(RequestHandle::new(Request::default()));
    let bag = request.get("attributes")?;
    bag.call("replace", &[parameters])?;
    Ok(bag)
}
