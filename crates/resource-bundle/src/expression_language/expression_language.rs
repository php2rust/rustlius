//! `ExpressionLanguage`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/ExpressionLanguage/ExpressionLanguage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\ExpressionLanguage\ExpressionLanguage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\DependencyInjection\ExpressionLanguage")
        .method(
            "__construct($cache = null, array $providers = [])",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let mut cache = args[0].clone();
    let mut providers = args[1].clone();
    if !cache.is_null() {
        if cache.is_a(r"Symfony\Component\ExpressionLanguage\ParserCache\ParserCacheInterface") {
            php::trigger_deprecation(&[
                &Value::from("sylius/resource-bundle"),
                &Value::from("1.2"),
                &Value::from(
                    "Passing an instance of \"%s\" as the first constructor argument of \"%s\" is \
                 deprecated. Pass an instance of \"%s\" instead.",
                ),
                &Value::from(
                    r"Symfony\Component\ExpressionLanguage\ParserCache\ParserCacheInterface",
                ),
                &Value::from(r"Sylius\Bundle\ResourceBundle\ExpressionLanguage\ExpressionLanguage"),
                &Value::from(r"Psr\Cache\CacheItemPoolInterface"),
            ])?;
            cache = construct(
                r"Symfony\Component\ExpressionLanguage\ParserCache\ParserCacheAdapter",
                &[&cache],
            )?;
        } else if !cache.is_a(r"Psr\Cache\CacheItemPoolInterface") {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Cache argument has to implement %s."),
                    &Value::from(r"Psr\Cache\CacheItemPoolInterface"),
                ])?],
            )?);
        }
    }
    php::array_unshift(
        &mut providers,
        &[&construct(
            r"Sylius\Bundle\ResourceBundle\ExpressionLanguage\NotNullExpressionFunctionProvider",
            &[],
        )?],
    )?;
    this.call_of(
        r"Symfony\Component\DependencyInjection\ExpressionLanguage",
        "__construct",
        &[&cache, &providers],
    )?;
    Ok(Value::Null)
}
