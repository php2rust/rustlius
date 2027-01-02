//! `TestHtmlAttributeExtension`.
//!
//! Upstream: sylius/twig-extra/src/Twig/Extension/TestHtmlAttributeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigExtra\Twig\Extension\TestHtmlAttributeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .property("private readonly string $environment")
        .property("private readonly bool $isDebugEnabled")
        .method(
            "__construct(string $environment, bool $isDebugEnabled)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("environment", args[0].clone())?;
    this.set("isDebugEnabled", args[1].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_test_html_attribute"),
            &{
                let this = this.clone();
                php::declared_closure(
                    CLASS,
                    "(string $name, ?string $value = null): string",
                    move |args| {
                        let this = &this;
                        let name = &args[0];
                        let value = &args[1];
                        if php::str_starts_with(&[&this.get("environment")?, &Value::from("test")])?
                            .is_truthy()
                            || this.get("isDebugEnabled")?.is_truthy()
                        {
                            return php::sprintf(&[
                                &Value::from("data-test-%s=\"%s\""),
                                name,
                                &php::strval(value)?,
                            ]);
                        }
                        Ok("".into())
                    },
                )
            },
            &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
        ]
    )?]))
}
