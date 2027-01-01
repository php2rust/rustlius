//! `TokenVariables`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/TokenVariables.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\TokenVariables";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\ExpressionLanguage\VariablesInterface"])
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
        ])
        .property("private ?TokenStorageInterface $tokenStorage")
        .method(
            "__construct(?TokenStorageInterface $tokenStorage = null)",
            constructor,
        )
        .method("getVariables(): array", get_variables)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("tokenStorage", args[0].clone())?;
    Ok(Value::Null)
}

/// `getVariables()`.
fn get_variables(this: &Value, _: &[Value]) -> Outcome {
    if this.get("tokenStorage")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The \"symfony/security-bundle\" must be installed and configured to use the \
                 \"token\" & \"user\" attribute. Try running \"composer require \
                 symfony/security-bundle\"",
            )],
        )?);
    }
    let mut token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null() {
        token = construct(
            r"Symfony\Component\Security\Core\Authentication\Token\NullToken",
            &[],
        )?;
    }
    Ok(Value::from(
        php_array!["token" => token.clone(), "user" => token.call("getUser", &[])?],
    ))
}
