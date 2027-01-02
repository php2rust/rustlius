//! `MergeRecursiveExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/MergeRecursiveExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Twig\MergeRecursiveExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFilters(): array", get_filters)
        .register();
}

/// `getFilters()`.
fn get_filters(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_merge_recursive"),
            &php::declared_closure(
                CLASS,
                "(array $firstArray, array $secondArray): array",
                move |args| {
                    let first_array = &args[0];
                    let second_array = &args[1];
                    php::array_merge_recursive(&[first_array, second_array])
                }
            )
        ]
    )?]))
}
