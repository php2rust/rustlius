//! `NotNullExpressionFunctionProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/ExpressionLanguage/NotNullExpressionFunctionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\ExpressionLanguage\NotNullExpressionFunctionProvider";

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
            &Value::from("notFoundOnNull"),
            &php::closure(move |args| {
                let result = &args[0];
                php::sprintf(&[
                    &Value::from(
                        "(null !== %1$s) ? %1$s : throw new NotFoundHttpException('Requested page is \
                 invalid.')",
                    ),
                    result,
                ])
            }),
            &php::closure(move |args| {
                let result = &args[1];
                if result.is_null() {
                    return Err(php::exception(
                        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
                        &[&Value::from("Requested page is invalid.")],
                    )?);
                }
                Ok(result.clone())
            })
        ]
    )?]))
}
