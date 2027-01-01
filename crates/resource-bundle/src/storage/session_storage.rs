//! `SessionStorage`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Storage/SessionStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Storage\SessionStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Storage\StorageInterface"])
        .import(&[r"Symfony\Component\HttpFoundation\Session\SessionInterface"])
        .property("private $requestStack")
        .method("__construct($requestStack)", constructor)
        .method("has(string $name): bool", has)
        .method("get(string $name, $default = null)", get)
        .method("set(string $name, $value): void", set)
        .method("remove(string $name): void", remove)
        .method("all(): array", all)
        .method("private getSession(): SessionInterface", get_session)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let request_stack = &args[0];
    if !request_stack.is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface")
        && !request_stack.is_a(r"Symfony\Component\HttpFoundation\RequestStack")
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The first argument of \"%s\" should be instance of \"%s\" or \"%s\""),
                &Value::from(r"Sylius\Bundle\ResourceBundle\Storage\SessionStorage::__construct"),
                &Value::from(r"Symfony\Component\HttpFoundation\Session\SessionInterface"),
                &Value::from(r"Symfony\Component\HttpFoundation\RequestStack"),
            ])?],
        )?);
    }
    if request_stack.is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface") {
        php::trigger_deprecation(&[
            &Value::from("sylius/resource-bundle"),
            &Value::from("1.10"),
            &Value::from(
                "Passing an instance of \"%s\" as the constructor argument for \"%s\" is \
                 deprecated and will not be supported in 2.0. Pass an instance of \"%s\" \
                 instead.",
            ),
            &Value::from(r"Symfony\Component\HttpFoundation\Session\SessionInterface"),
            &Value::from(r"Sylius\Bundle\ResourceBundle\Storage\SessionStorage"),
            &Value::from(r"Symfony\Component\HttpFoundation\RequestStack"),
        ])?;
    }
    this.set("requestStack", request_stack.clone())?;
    Ok(Value::Null)
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("getSession", &[])?.call("has", &[name])
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    this.call("getSession", &[])?.call("get", &[name, default])
}

/// `set()`.
fn set(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.call("getSession", &[])?.call("set", &[name, value])?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("getSession", &[])?.call("remove", &[name])?;
    Ok(Value::Null)
}

/// `all()`.
fn all(this: &Value, _: &[Value]) -> Outcome {
    this.call("getSession", &[])?.call("all", &[])
}

/// `getSession()`.
fn get_session(this: &Value, _: &[Value]) -> Outcome {
    match php::attempt(|| {
        if this
            .get("requestStack")?
            .is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface")
        {
            return this.get("requestStack");
        }
        this.get("requestStack")?.call("getSession", &[])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\HttpFoundation\Exception\SessionNotFoundException"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Resource\Exception\StorageUnavailableException",
                &[&exception.call("getMessage", &[])?, &exception],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
}
