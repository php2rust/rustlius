//! `PrioritizedServiceRegistry`.
//!
//! Upstream: sylius/registry/src/PrioritizedServiceRegistry.php

use std::cmp::Reverse;

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Registry\PrioritizedServiceRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Registry\PrioritizedServiceRegistryInterface"])
        .property("private $registry = []")
        .property("private $sorted = true")
        .property("private $interface")
        .property("private $context")
        .method(
            "__construct(string $interface, string $context = 'service')",
            constructor,
        )
        .method("all(): iterable", all)
        .method("register($service, int $priority = 0): void", register)
        .method("unregister($service): void", unregister)
        .method("has($service): bool", has)
        .method(
            "private assertServiceHaveType(object $service): void",
            assert_service_have_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let interface = &args[0];
    let context = &args[1];
    this.set("interface", interface.clone())?;
    this.set("context", context.clone())?;
    Ok(Value::Null)
}

/// `all()`.
fn all(this: &Value, _: &[Value]) -> Outcome {
    let mut records: Vec<Value> = this
        .get("registry")?
        .pairs()?
        .into_iter()
        .map(|(_, record)| record)
        .collect();
    if same(&this.get("sorted")?, &Value::from(false)) {
        let mut sorted = Vec::with_capacity(records.len());
        for record in records {
            let priority = ops::to_int(&record.item(&Value::from("priority"))?);
            sorted.push((priority, record));
        }
        sorted.sort_by_key(|(priority, _)| Reverse(*priority));
        records = sorted.into_iter().map(|(_, record)| record).collect();
        this.set("registry", Value::from(PhpArray::list(records.clone())))?;
        this.set("sorted", Value::from(true))?;
    }
    let services: Outcome<Vec<Value>> = records
        .iter()
        .map(|record| record.item(&Value::from("service")))
        .collect();
    Ok(PhpArray::list(services?).into())
}

/// `register()`.
fn register(this: &Value, args: &[Value]) -> Outcome {
    let service = &args[0];
    let priority = &args[1];
    this.call("assertServiceHaveType", &[service])?;
    this.assign_item(
        "registry",
        &[None],
        Value::from(php_array!["service" => service.clone(), "priority" => priority.clone()]),
    )?;
    this.set("sorted", Value::from(false))?;
    Ok(Value::Null)
}

/// `unregister()`.
fn unregister(this: &Value, args: &[Value]) -> Outcome {
    let service = &args[0];
    if !this.call("has", &[service])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Registry\NonExistingServiceException",
            &[
                &this.get("context")?,
                &php::get_class(&[service])?,
                &php::array_map(&[
                    &Value::from("get_class"),
                    &php::array_column(&[&this.get("registry")?, &Value::from("service")])?,
                ])?,
            ],
        )?);
    }
    this.set(
        "registry",
        php::array_filter(&[&this.get("registry")?, &{
            let service = service.clone();
            php::closure(move |args| {
                let record = &args[0];
                Ok(Value::from(!same(
                    &record.item(&Value::from("service"))?,
                    &service,
                )))
            })
        }])?,
    )?;
    Ok(Value::Null)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let service = &args[0];
    this.call("assertServiceHaveType", &[service])?;
    for (_, record) in this.get("registry")?.pairs()? {
        if same(&record.item(&Value::from("service"))?, service) {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `assertServiceHaveType()`.
fn assert_service_have_type(this: &Value, args: &[Value]) -> Outcome {
    let service = &args[0];
    if !service.is_a(&this.get("interface")?.text()?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("%s needs to implements \"%s\", \"%s\" given."),
                &this.get("context")?,
                &this.get("interface")?,
                &php::get_class(&[service])?,
            ])?],
        )?);
    }
    Ok(Value::Null)
}
