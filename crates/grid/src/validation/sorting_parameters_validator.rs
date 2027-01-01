//! `SortingParametersValidator`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Validation/SortingParametersValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Validation\SortingParametersValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Validation\SortingParametersValidatorInterface"])
        .method(
            "validateSortingParameters(array $sorting, array $enabledFields): void",
            validate_sorting_parameters,
        )
        .register();
}

/// `validateSortingParameters()`.
fn validate_sorting_parameters(_: &Value, args: &[Value]) -> Outcome {
    let sorting = &args[0];
    let enabled_fields = &args[1];
    for (_, key) in php::array_keys(&[enabled_fields])?.pairs()? {
        if php::array_key_exists(&[&key, sorting])?.is_truthy()
            && !php::in_array(&[
                &sorting.item(&key)?,
                &Value::from(php_array!["asc", "desc"]),
            ])?
            .is_truthy()
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
                &[&php::sprintf(&[
                    &Value::from("%s is not valid, use asc or desc instead."),
                    &sorting.item(&key)?,
                ])?],
            )?);
        }
    }
    Ok(Value::Null)
}
