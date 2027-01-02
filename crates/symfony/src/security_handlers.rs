//! The handlers of a sign-in that an application's own class extends.
//!
//! Upstream: symfony/security-http Authentication/DefaultAuthenticationSuccessHandler.php Authentication/DefaultAuthenticationFailureHandler.php

use std::sync::LazyLock;

use php_class::prelude::*;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_security_bundle::services::register_classes;

use crate::port_object;

const SUCCESS: &str =
    r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationSuccessHandler";
const FAILURE: &str =
    r"Symfony\Component\Security\Http\Authentication\DefaultAuthenticationFailureHandler";
const SUCCESS_INTERFACE: &str =
    r"Symfony\Component\Security\Http\Authentication\AuthenticationSuccessHandlerInterface";
const FAILURE_INTERFACE: &str =
    r"Symfony\Component\Security\Http\Authentication\AuthenticationFailureHandlerInterface";

/// The classes that the port of the bundle can make.
static PORT: LazyLock<ClassRegistry> = LazyLock::new(|| {
    let mut registry = ClassRegistry::new();
    register_classes(&mut registry);
    registry
});

/// Registers the classes. They are abstract here: the container makes the
/// port's own object, and only a subclass is an object of this class.
pub fn declare() {
    Class::new(SUCCESS)
        .abstract_class()
        .implements(&[SUCCESS_INTERFACE])
        .property("private $handler")
        .method(
            "__construct($httpUtils, array $options = [], $logger = null)",
            |this, arguments| {
                this.set("handler", port_object(&PORT, SUCCESS, arguments)?)?;
                Ok(Value::Null)
            },
        )
        .method(
            "onAuthenticationSuccess($request, $token)",
            |this, arguments| call(this, "onAuthenticationSuccess", arguments),
        )
        .method("getOptions(): array", |this, arguments| {
            call(this, "getOptions", arguments)
        })
        .method("setOptions(array $options): void", |this, arguments| {
            call(this, "setOptions", arguments)
        })
        .method("getFirewallName(): ?string", |this, arguments| {
            call(this, "getFirewallName", arguments)
        })
        .method(
            "setFirewallName(string $firewallName): void",
            |this, arguments| call(this, "setFirewallName", arguments),
        )
        .register();
    Class::new(FAILURE)
        .abstract_class()
        .implements(&[FAILURE_INTERFACE])
        .property("private $handler")
        .method(
            "__construct($httpKernel, $httpUtils, array $options = [], $logger = null, \
             ?string $firewallName = null)",
            |this, arguments| {
                this.set("handler", port_object(&PORT, FAILURE, arguments)?)?;
                Ok(Value::Null)
            },
        )
        .method(
            "onAuthenticationFailure($request, $exception)",
            |this, arguments| call(this, "onAuthenticationFailure", arguments),
        )
        .method("getOptions(): array", |this, arguments| {
            call(this, "getOptions", arguments)
        })
        .method("setOptions(array $options): void", |this, arguments| {
            call(this, "setOptions", arguments)
        })
        .register();
}

fn call(this: &Value, method: &str, arguments: &[Value]) -> Outcome {
    let arguments: Vec<&Value> = arguments.iter().collect();
    this.get("handler")?.call(method, &arguments)
}
