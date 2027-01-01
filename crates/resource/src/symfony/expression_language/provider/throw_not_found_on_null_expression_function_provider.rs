//! `ThrowNotFoundOnNullExpressionFunctionProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/Provider/ThrowNotFoundOnNullExpressionFunctionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\Provider\ThrowNotFoundOnNullExpressionFunctionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\ExpressionLanguage\ExpressionFunctionProviderInterface"])
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `getFunctions()`.
fn get_functions(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Symfony\Component\ExpressionLanguage\ExpressionFunction",
        &[
            &Value::from("throw_not_found_on_null"),
            &php::closure(move |args| {
                let value = &args[0];
                let args_ = php::rest(args, 1);
                let message = match args_.item(&Value::from(0))? {
                    Value::Null => "".into(),
                    value => value,
                };
                php::sprintf(&[
                    &Value::from(
                        r"(null !== %1$s) ? %1$s : throw new \Symfony\Component\HttpKernel\Exception\NotFoundHttpException(%2$s)",
                    ),
                    value,
                    &message,
                ])
            }),
            &php::closure(move |args| {
                let value = &args[1];
                let message = &args[2];
                if value.is_null() {
                    return Err(php::exception(
                        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
                        &[&match message.clone() {
                            Value::Null => "".into(),
                            value => value,
                        }],
                    )?);
                }
                Ok(value.clone())
            })
        ]
    )?]))
}
