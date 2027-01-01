//! `HookableConditionChecker`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Checker/HookableConditionChecker.php

use php_class::prelude::*;

use crate::provider::exception::invalid_expression_exception as invalid_expression;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Checker\HookableConditionChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hookable\Checker\HookableConditionCheckerInterface"])
        .import(&[
            r"Sylius\TwigHooks\Hookable\AbstractHookable",
            r"Symfony\Component\ExpressionLanguage\ExpressionLanguage",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
        ])
        .property("private readonly ExpressionLanguage $expressionLanguage")
        .property("private readonly ?AuthorizationCheckerInterface $authorizationChecker")
        .property("private readonly ?TokenStorageInterface $tokenStorage")
        .method(
            "__construct(\
                 ExpressionLanguage $expressionLanguage, ?AuthorizationCheckerInterface \
                 $authorizationChecker = null, ?TokenStorageInterface $tokenStorage = null)",
            constructor,
        )
        .method(
            "isEnabled(AbstractHookable $hookable, array $context): bool",
            is_enabled,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("expressionLanguage", args[0].clone())?;
    this.set("authorizationChecker", args[1].clone())?;
    this.set("tokenStorage", args[2].clone())?;
    Ok(Value::Null)
}

/// `isEnabled()`.
fn is_enabled(this: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let context = &args[1];
    let condition = hookable.get("condition")?;
    if condition.is_null() {
        return Ok(Value::from(true));
    }
    let token = match this.get("tokenStorage")? {
        Value::Null => Value::Null,
        storage => storage.call("getToken", &[])?,
    };
    let user = match token {
        Value::Null => Value::Null,
        token => token.call("getUser", &[])?,
    };
    let bag = construct(r"Sylius\TwigHooks\Bag\DataBag", &[context])?;
    let values = php::array_merge(&[
        context,
        &Value::from(php_array!["user" => user, "_context" => bag]),
    ])?;
    let expression_language = php::clone(&this.get("expressionLanguage")?)?;
    expression_language.call(
        "register",
        &[
            &Value::from("is_granted"),
            &php::closure(|args| {
                let arguments = php::rest(args, 0);
                php::sprintf(&[
                    &Value::from("is_granted(%s)"),
                    &php::implode(&[&Value::from(", "), &arguments])?,
                ])
            }),
            &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let attribute = &args[1];
                    let subject = &args[2];
                    if this.get("authorizationChecker")?.is_null() {
                        return Ok(Value::from(false));
                    }
                    this.get("authorizationChecker")?
                        .call("isGranted", &[attribute, subject])
                })
            },
        ],
    )?;
    let expression = php::substr(&[&condition, &Value::from(2)])?;
    expression_language
        .call("evaluate", &[&expression, &values])
        .map(|answer| Value::from(answer.is_truthy()))
        .map_err(|thrown| {
            invalid_expression::thrown("condition", &condition, hookable, thrown)
                .unwrap_or_else(|thrown| thrown)
        })
}
