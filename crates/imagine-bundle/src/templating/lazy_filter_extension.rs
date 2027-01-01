//! `LazyFilterExtension`.
//!
//! Upstream: liip/imagine-bundle/Templating/LazyFilterExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Templating\LazyFilterExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFilters(): array", get_filters)
        .method("getName()", get_name)
        .register();
}

/// `getFilters()`.
fn get_filters(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("imagine_filter"),
                &Value::from(php_array![
                    r"Liip\ImagineBundle\Templating\LazyFilterRuntime",
                    "filter"
                ])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("imagine_filter_cache"),
                &Value::from(php_array![
                    r"Liip\ImagineBundle\Templating\LazyFilterRuntime",
                    "filterCache"
                ])
            ]
        )?
    ]))
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("liip_imagine_lazy".into())
}
