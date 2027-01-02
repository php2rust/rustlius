//! An application's own expression language, which extends the one of the
//! container.
//!
//! Upstream: none

use php_class::prelude::*;

const SHOP: &str = "Shop\\ExpressionLanguage";

/// `new Shop\ExpressionLanguage()`, whose constructor calls the one of its
/// parent.
fn language() -> Outcome {
    symfony_objects::declare();
    Class::new(SHOP)
        .extends(r"Symfony\Component\DependencyInjection\ExpressionLanguage")
        .method(
            "__construct($cache = null, array $providers = [])",
            |this, arguments| {
                this.call_of(
                    r"Symfony\Component\DependencyInjection\ExpressionLanguage",
                    "__construct",
                    &[&arguments[0], &arguments[1]],
                )
            },
        )
        .register();
    construct(SHOP, &[])
}

#[test]
fn an_own_language_evaluates_an_expression() {
    let given = language().and_then(|language| {
        let names = Value::from(php_array!["price" => 4]);
        language.call("evaluate", &[&"price * 2".into(), &names])
    });
    assert_eq!(given.map_err(|error| error.message), Ok(8.into()));
}
