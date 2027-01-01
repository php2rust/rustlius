//! `SessionFilterStorage`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Storage/SessionFilterStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Storage\SessionFilterStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\GridBundle\Storage\FilterStorageInterface"])
        .import(&[
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Session\SessionInterface",
        ])
        .property("private readonly RequestStack $requestStack")
        .method("__construct(RequestStack $requestStack)", constructor)
        .method("set(array $filters): void", set)
        .method("all(): array", all)
        .method("hasFilters(): bool", has_filters)
        .method("private getSession(): SessionInterface", get_session)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    Ok(Value::Null)
}

/// `set()`.
fn set(this: &Value, args: &[Value]) -> Outcome {
    let filters = &args[0];
    this.call("getSession", &[])?
        .call("set", &[&Value::from("filters"), filters])?;
    Ok(Value::Null)
}

/// `all()`.
fn all(this: &Value, _: &[Value]) -> Outcome {
    let all = match this
        .call("getSession", &[])?
        .call("all", &[])?
        .item(&Value::from("filters"))?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    Ok(all)
}

/// `hasFilters()`.
fn has_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!same(
        &Value::from(PhpArray::new()),
        &this.call("getSession", &[])?.call(
            "get",
            &[&Value::from("filters"), &Value::from(PhpArray::new())],
        )?,
    )))
}

/// `getSession()`.
fn get_session(this: &Value, _: &[Value]) -> Outcome {
    this.get("requestStack")?.call("getSession", &[])
}
