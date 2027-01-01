//! `CsrfProtectionEnabledExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/CsrfProtectionEnabledExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\CsrfProtectionEnabledExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Symfony\Component\DependencyInjection\ContainerInterface"])
        .property("private readonly ContainerInterface $container")
        .method("__construct(ContainerInterface $container)", constructor)
        .method("getFunctions(): array", get_functions)
        .method(
            "isCsrfProtectionEnabled(): bool",
            is_csrf_protection_enabled,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("container", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_csrf_protection_enabled"),
            &Value::from(php_array![this.clone(), "isCsrfProtectionEnabled"])
        ]
    )?]))
}

/// `isCsrfProtectionEnabled()`.
fn is_csrf_protection_enabled(this: &Value, _: &[Value]) -> Outcome {
    this.get("container")?
        .call("has", &[&Value::from("security.csrf.token_manager")])
}
