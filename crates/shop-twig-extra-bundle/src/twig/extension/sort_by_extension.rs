//! `SortByExtension`.
//!
//! Upstream: sylius/twig-extra/src/Twig/Extension/SortByExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigExtra\Twig\Extension\SortByExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .method("getFilters(): array", get_filters)
        .method(
            "sortBy(iterable $iterable, string $field, string $order = 'ASC'): array",
            sort_by,
        )
        .method(
            "private transformIterableToArray(iterable $iterable): array",
            transform_iterable_to_array,
        )
        .register();
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_sort_by"),
            &Value::from(php_array![this.clone(), "sortBy"])
        ]
    )?]))
}

/// `sortBy()`.
fn sort_by(this: &Value, args: &[Value]) -> Outcome {
    let iterable = &args[0];
    let field = &args[1];
    let order = &args[2];
    let mut array = this.call("transformIterableToArray", &[iterable])?;
    php::usort(
        &mut array,
        &[&{
            let field = field.clone();
            let order = order.clone();
            php::closure(move |args| {
                let first_element = &args[0];
                let second_element = &args[1];
                let accessor = call_static(
                    r"Symfony\Component\PropertyAccess\PropertyAccess",
                    "createPropertyAccessor",
                    &[],
                )?;
                let first_property =
                    php::strval(&accessor.call("getValue", &[first_element, &field])?)?;
                let second_property =
                    php::strval(&accessor.call("getValue", &[second_element, &field])?)?;
                let mut result = php::strnatcasecmp(&[&first_property, &second_property])?;
                if same(&Value::from("DESC"), &order) {
                    result = ops::mul(&result, &Value::from(-1))?;
                }
                Ok(result)
            })
        }],
    )?;
    Ok(array)
}

/// `transformIterableToArray()`.
fn transform_iterable_to_array(_: &Value, args: &[Value]) -> Outcome {
    let iterable = &args[0];
    if php::is_array(&[iterable])?.is_truthy() {
        return Ok(iterable.clone());
    }
    php::iterator_to_array(&[iterable])
}
