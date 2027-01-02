//! `MergeRecursiveExtension`.
//!
//! Upstream: sylius/twig-extra/src/Twig/Extension/MergeRecursiveExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigExtra\Twig\Extension\MergeRecursiveExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFilters(): array", get_filters)
        .method("mergeRecursive(array ...$arrays): array", merge_recursive)
        .register();
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[&Value::from("sylius_merge_recursive"), &{
            let this = this.clone();
            php::declared_closure(
                CLASS,
                "(array $firstArray, array $secondArray): array",
                move |args| {
                    let this = &this;
                    let first_array = &args[0];
                    let second_array = &args[1];
                    this.call("mergeRecursive", &[first_array, second_array])
                },
            )
        }]
    )?]))
}

/// `mergeRecursive()`.
fn merge_recursive(_: &Value, args: &[Value]) -> Outcome {
    let arrays = php::rest(args, 0);
    php::array_merge_recursive(&php::values(&arrays)?.iter().collect::<Vec<_>>())
}
