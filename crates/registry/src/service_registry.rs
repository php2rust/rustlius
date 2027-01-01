//! `ServiceRegistry`.
//!
//! Upstream: sylius/registry/src/ServiceRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Registry\ServiceRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Registry\ServiceRegistryInterface"])
        .property("private $services = []")
        .property("private $className")
        .property("private $context")
        .method(
            "__construct(string $className, string $context = 'service')",
            constructor,
        )
        .getter("all(): array", "services")
        .method("register(string $identifier, $service): void", register)
        .method("unregister(string $identifier): void", unregister)
        .method("has(string $identifier): bool", has)
        .method("get(string $identifier): object", get)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let class_name = &args[0];
    let context = &args[1];
    this.set("className", class_name.clone())?;
    this.set("context", context.clone())?;
    Ok(Value::Null)
}

/// `register()`.
fn register(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    let service = &args[1];
    if this.call("has", &[identifier])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Registry\ExistingServiceException",
            &[&this.get("context")?, identifier],
        )?);
    }
    if !service.is_a(&this.get("className")?.text()?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("%s needs to be of type \"%s\", \"%s\" given."),
                &php::ucfirst(&[&this.get("context")?])?,
                &this.get("className")?,
                &php::get_class(&[service])?,
            ])?],
        )?);
    }
    this.assign_item("services", &[Some(identifier.clone())], service.clone())?;
    Ok(Value::Null)
}

/// `unregister()`.
fn unregister(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    if !this.call("has", &[identifier])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Registry\NonExistingServiceException",
            &[
                &this.get("context")?,
                identifier,
                &php::array_keys(&[&this.get("services")?])?,
            ],
        )?);
    }
    this.unset_item("services", identifier)?;
    Ok(Value::Null)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    Ok(Value::from(this.get("services")?.has_item(identifier)?))
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    if !this.call("has", &[identifier])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Registry\NonExistingServiceException",
            &[
                &this.get("context")?,
                identifier,
                &php::array_keys(&[&this.get("services")?])?,
            ],
        )?);
    }
    this.get("services")?.item(identifier)
}
