//! `ArgumentParser`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/ArgumentParser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\ArgumentParser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\ExpressionLanguage\ArgumentParserInterface"])
        .import(&[r"Symfony\Component\ExpressionLanguage\ExpressionLanguage"])
        .property("private readonly ExpressionLanguage $expressionLanguage")
        .property("private readonly VariablesCollectionInterface $variablesCollection")
        .method(
            "__construct(\
                 ExpressionLanguage $expressionLanguage, VariablesCollectionInterface \
                 $variablesCollection, ?iterable $providers = null)",
            constructor,
        )
        .method(
            "parseExpression(string $expression, array $variables = []): mixed",
            parse_expression,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("expressionLanguage", args[0].clone())?;
    this.set("variablesCollection", args[1].clone())?;
    let providers = &args[2];
    for (_, provider) in (match providers.clone() {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })
    .pairs()?
    {
        assert::is_instance_of(&[
            &provider,
            &Value::from(
                r"Symfony\Component\ExpressionLanguage\ExpressionFunctionProviderInterface",
            ),
        ])?;
        this.get("expressionLanguage")?
            .call("registerProvider", &[&provider])?;
    }
    Ok(Value::Null)
}

/// `parseExpression()`.
fn parse_expression(this: &Value, args: &[Value]) -> Outcome {
    let expression = &args[0];
    let variables = &args[1];
    this.get("expressionLanguage")?.call(
        "evaluate",
        &[
            expression,
            &php::array_merge(&[
                &this.get("variablesCollection")?.call("getVariables", &[])?,
                variables,
            ])?,
        ],
    )
}
