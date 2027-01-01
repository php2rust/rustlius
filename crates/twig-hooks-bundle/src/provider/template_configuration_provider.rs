//! `TemplateConfigurationProvider`.
//!
//! Upstream: sylius/twig-hooks/src/Provider/TemplateConfigurationProvider.php

use php_class::prelude::*;

use super::exception::invalid_expression_exception as invalid_expression;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Provider\TemplateConfigurationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Provider\TemplateConfigurationProviderInterface"])
        .import(&[
            r"Sylius\TwigHooks\Hookable\HookableTemplate",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
            r"Symfony\Component\ExpressionLanguage\ExpressionLanguage",
        ])
        .property("private readonly ExpressionLanguage $expressionLanguage")
        .method(
            "__construct(ExpressionLanguage $expressionLanguage)",
            constructor,
        )
        .method(
            "provide(HookableTemplate $hookable, HookableMetadata $metadata): array",
            provide,
        )
        .method(
            "private mapArrayRecursively(callable $callback, array $array): array",
            map_array_recursively,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("expressionLanguage", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let metadata = &args[1];
    let values = Value::from(php_array!["_context" => metadata.get("context")?]);
    let evaluate = {
        let (this, hookable) = (this.clone(), hookable.clone());
        php::closure(move |args| evaluate(&this, &hookable, &values, &args[0]))
    };
    this.call(
        "mapArrayRecursively",
        &[&evaluate, &hookable.get("configuration")?],
    )
}

/// The value of a text that starts with `@=`, which is an expression;
/// another value stays as it is.
fn evaluate(this: &Value, hookable: &Value, values: &Value, value: &Value) -> Outcome {
    let is_expression = php::is_string(&[value])?.is_truthy()
        && php::str_starts_with(&[value, &Value::from("@=")])?.is_truthy();
    if !is_expression {
        return Ok(value.clone());
    }
    let expression = php::substr(&[value, &Value::from(2)])?;
    this.get("expressionLanguage")?
        .call("evaluate", &[&expression, values])
        .map_err(|thrown| {
            invalid_expression::thrown("expression", value, hookable, thrown)
                .unwrap_or_else(|thrown| thrown)
        })
}

/// `mapArrayRecursively()`.
fn map_array_recursively(this: &Value, args: &[Value]) -> Outcome {
    let callback = &args[0];
    let array = &args[1];
    let mut result = Value::from(PhpArray::new());
    for (key, value) in array.pairs()? {
        php::assign(
            &mut result,
            &[Some(key.clone())],
            if php::is_array(&[&value])?.is_truthy() {
                this.call("mapArrayRecursively", &[callback, &value])?
            } else {
                callback.run(&[&value])?
            },
        )?;
    }
    Ok(result)
}
