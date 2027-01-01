//! `RequestVariables`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/RequestVariables.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\RequestVariables";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\ExpressionLanguage\VariablesInterface"])
        .import(&[r"Symfony\Component\HttpFoundation\RequestStack"])
        .property("private RequestStack $requestStack")
        .method("__construct(RequestStack $requestStack)", constructor)
        .method("getVariables(): array", get_variables)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    Ok(Value::Null)
}

/// `getVariables()`.
fn get_variables(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["request" => this.get("requestStack")?.call("getCurrentRequest", &[])?],
    ))
}
