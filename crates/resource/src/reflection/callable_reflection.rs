//! `CallableReflection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Reflection/CallableReflection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Reflection\CallableReflection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&["ReflectionFunctionAbstract"])
        .method(
            "static from(callable $callable): ReflectionFunctionAbstract",
            from,
        )
        .register();
}

/// `from()`.
fn from(_: &Value, args: &[Value]) -> Outcome {
    let mut callable = args[0].clone();
    if callable.is_a("Closure") {
        return construct("ReflectionFunction", &[&callable]);
    }
    if php::is_string(&[&callable])?.is_truthy() {
        let callable_parts = php::explode(&[&Value::from("::"), &callable])?;
        let object = callable_parts.item(&Value::from(0))?;
        return Ok(
            if ops::less(&Value::from(1), &php::count(&[&callable_parts])?) {
                construct(
                    "ReflectionMethod",
                    &[&object, &callable_parts.item(&Value::from(1))?],
                )?
            } else {
                construct("ReflectionFunction", &[&callable])?
            },
        );
    }
    if !php::is_array(&[&callable])?.is_truthy() {
        callable = Value::from(php_array![callable.clone(), "__invoke"]);
    }
    construct(
        "ReflectionMethod",
        &[
            &callable.item(&Value::from(0))?,
            &callable.item(&Value::from(1))?,
        ],
    )
}
