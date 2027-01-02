//! The expression language that an application's own class extends, and the
//! functions that it adds.
//!
//! Upstream: symfony/dependency-injection ExpressionLanguage.php

use std::sync::LazyLock;

use php_class::prelude::*;
use php_class::service::register_constructor;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::to_thrown;
use symfony_http_kernel::expression_services::{
    CONTAINER_EXPRESSION_LANGUAGE, EXPRESSION_LANGUAGE, register_classes,
};

const FUNCTION: &str = r"Symfony\Component\ExpressionLanguage\ExpressionFunction";

/// The classes that the port of the component can make.
static PORT: LazyLock<ClassRegistry> = LazyLock::new(|| {
    let mut registry = ClassRegistry::new();
    register_classes(&mut registry);
    registry
});

/// Registers the classes. The language is abstract here: the container
/// makes the port's own object, and only a subclass is an object of this
/// class.
pub fn declare() {
    register_constructor(FUNCTION, |arguments| port_object(FUNCTION, arguments));
    Class::new(CONTAINER_EXPRESSION_LANGUAGE)
        .abstract_class()
        .extends(EXPRESSION_LANGUAGE)
        .property("private $language")
        .method(
            "__construct($cache = null, iterable $providers = [], ?callable $serviceCompiler \
             = null, ?Closure $getEnv = null)",
            |this, arguments| {
                let language = port_object(CONTAINER_EXPRESSION_LANGUAGE, arguments)?;
                this.set("language", language)?;
                Ok(Value::Null)
            },
        )
        .method(
            "compile($expression, array $names = []): string",
            |this, arguments| call(this, "compile", arguments),
        )
        .method(
            "evaluate($expression, array $values = []): mixed",
            |this, arguments| call(this, "evaluate", arguments),
        )
        .method(
            "lint($expression, ?array $names, int $flags = 0): void",
            |this, arguments| call(this, "lint", arguments),
        )
        .method("registerProvider($provider): void", |this, arguments| {
            call(this, "registerProvider", arguments)
        })
        .register();
}

fn call(this: &Value, method: &str, arguments: &[Value]) -> Outcome {
    let arguments: Vec<&Value> = arguments.iter().collect();
    this.get("language")?.call(method, &arguments)
}

/// `new $class(...$arguments)` of the port.
fn port_object(class: &str, arguments: &[Value]) -> Outcome {
    let constructor = PORT
        .class(class)
        .and_then(|class| class.constructor.clone());
    let arguments = PhpArray::list(arguments.iter().cloned());
    constructor.map_or(Ok(Value::Null), |constructor| {
        constructor.call(&arguments).map_err(to_thrown)
    })
}
