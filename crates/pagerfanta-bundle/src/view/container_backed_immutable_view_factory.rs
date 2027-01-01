//! `ContainerBackedImmutableViewFactory`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/View/ContainerBackedImmutableViewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\View\ContainerBackedImmutableViewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\View\ViewFactoryInterface"])
        .import(&[
            r"Pagerfanta\View\ViewInterface",
            r"Psr\Container\ContainerInterface",
        ])
        .property("private readonly ContainerInterface $container")
        .property("private readonly array $serviceMap")
        .method(
            "__construct(ContainerInterface $container, array $serviceMap)",
            constructor,
        )
        .method("add(array $views): void", add)
        .method("all(): array", all)
        .method("clear(): void", clear)
        .method("get(string $name): ViewInterface", get)
        .method("has(string $name): bool", has)
        .method("remove(string $name): void", remove)
        .method("set(string $name, ViewInterface $view): void", set)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("container", args[0].clone())?;
    this.set("serviceMap", args[1].clone())?;
    Ok(Value::Null)
}

/// `add()`.
fn add(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"BabDev\PagerfantaBundle\Exception\ImmutableViewFactoryException",
        &[&php::sprintf(&[
            &Value::from("\"%s\" cannot be modified after instantiation."),
            &Value::from(r"BabDev\PagerfantaBundle\View\ContainerBackedImmutableViewFactory"),
        ])?],
    )?)
}

/// `all()`.
fn all(this: &Value, _: &[Value]) -> Outcome {
    let mut views = Value::from(PhpArray::new());
    for (_, view_name) in php::array_keys(&[&this.get("serviceMap")?])?.pairs()? {
        php::assign(
            &mut views,
            &[Some(view_name.clone())],
            this.call("get", &[&view_name])?,
        )?;
    }
    Ok(views)
}

/// `clear()`.
fn clear(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"BabDev\PagerfantaBundle\Exception\ImmutableViewFactoryException",
        &[&php::sprintf(&[
            &Value::from("\"%s\" cannot be modified after instantiation."),
            &Value::from(r"BabDev\PagerfantaBundle\View\ContainerBackedImmutableViewFactory"),
        ])?],
    )?)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.call("has", &[name])?.is_truthy() {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The view \"%s\" does not exist."),
                name,
            ])?],
        )?);
    }
    this.get("container")?.call("get", &[name])
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.get("container")?.call("has", &[name])
}

/// `remove()`.
fn remove(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"BabDev\PagerfantaBundle\Exception\ImmutableViewFactoryException",
        &[&php::sprintf(&[
            &Value::from("\"%s\" cannot be modified after instantiation."),
            &Value::from(r"BabDev\PagerfantaBundle\View\ContainerBackedImmutableViewFactory"),
        ])?],
    )?)
}

/// `set()`.
fn set(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"BabDev\PagerfantaBundle\Exception\ImmutableViewFactoryException",
        &[&php::sprintf(&[
            &Value::from("\"%s\" cannot be modified after instantiation."),
            &Value::from(r"BabDev\PagerfantaBundle\View\ContainerBackedImmutableViewFactory"),
        ])?],
    )?)
}
