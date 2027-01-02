//! `TestFormAttributeExtension`.
//!
//! Upstream: sylius/twig-extra/src/Twig/Extension/TestFormAttributeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigExtra\Twig\Extension\TestFormAttributeExtension";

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
        .method(
            "getTestFormAttribute(string $name, ?string $value = null): array",
            get_test_form_attribute,
        )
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
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_test_form_attribute"),
                &php::bound(this, "getTestFormAttribute"),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_test_form_attributes"),
                &{
                    let this = this.clone();
                    php::declared_closure(CLASS, "(array $attributes): array", move |args| {
                        let this = &this;
                        let attributes = &args[0];
                        if !php::str_starts_with(&[
                            &this.get("environment")?,
                            &Value::from("test"),
                        ])?
                        .is_truthy()
                            && same(&this.get("isDebugEnabled")?, &Value::from(false))
                        {
                            return Ok(Value::from(PhpArray::new()));
                        }
                        let mut result = Value::from(PhpArray::new());
                        for (name, value) in attributes.pairs()? {
                            php::assign(
                                &mut result,
                                &[Some(php::sprintf(&[&Value::from("data-test-%s"), &name])?)],
                                php::strval(&value)?,
                            )?;
                        }
                        Ok(Value::from(php_array!["attr" => result.clone()]))
                    })
                },
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?
    ]))
}

/// `getTestFormAttribute()`.
fn get_test_form_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    if php::str_starts_with(&[&this.get("environment")?, &Value::from("test")])?.is_truthy()
        || this.get("isDebugEnabled")?.is_truthy()
    {
        return Ok(Value::from(
            php_array!["attr" => Value::from(php_array![php::key(&php::concat(&[&Value::from("data-test-"), name])?)? => php::strval(value)?])],
        ));
    }
    Ok(Value::from(PhpArray::new()))
}
