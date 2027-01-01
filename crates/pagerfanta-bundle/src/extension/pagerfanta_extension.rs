//! `PagerfantaExtension`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Twig/Extension/PagerfantaExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Twig\Extension\PagerfantaExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `getFunctions()`.
fn get_functions(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("pagerfanta"),
                &Value::from(php_array![
                    r"Pagerfanta\Twig\Extension\PagerfantaRuntime",
                    "renderPagerfanta"
                ]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("pagerfanta_page_url"),
                &Value::from(php_array![
                    r"Pagerfanta\Twig\Extension\PagerfantaRuntime",
                    "getPageUrl"
                ])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("pagerfanta_position_url"),
                &Value::from(php_array![
                    r"Pagerfanta\Twig\Extension\PagerfantaRuntime",
                    "getPositionUrl"
                ])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("pagerfanta_encode_cursor"),
                &Value::from(php_array![
                    r"Pagerfanta\Twig\Extension\PagerfantaRuntime",
                    "encodeCursor"
                ])
            ]
        )?
    ]))
}
