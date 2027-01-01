//! `FilterExtension`.
//!
//! Upstream: liip/imagine-bundle/Templating/FilterExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Templating\FilterExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .uses(crate::templating::filter::filter)
        .method("getFilters(): array", get_filters)
        .register();
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("imagine_filter"),
                &Value::from(php_array![this.clone(), "filter"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("imagine_filter_cache"),
                &Value::from(php_array![this.clone(), "filterCache"])
            ]
        )?
    ]))
}
