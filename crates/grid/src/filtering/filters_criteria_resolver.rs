//! `FiltersCriteriaResolver`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filtering/FiltersCriteriaResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filtering\FiltersCriteriaResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Filtering\FiltersCriteriaResolverInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
        ])
        .method(
            "hasCriteria(Grid $grid, Parameters $parameters): bool",
            has_criteria,
        )
        .method(
            "getCriteria(Grid $grid, Parameters $parameters): array",
            get_criteria,
        )
        .method(
            "private getFiltersDefaultCriteria(array $filters): array",
            get_filters_default_criteria,
        )
        .register();
}

/// `hasCriteria()`.
fn has_criteria(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
    Ok(Value::from(
        parameters
            .call("has", &[&Value::from("criteria")])?
            .is_truthy()
            || this
                .call(
                    "getFiltersDefaultCriteria",
                    &[&grid.call("getFilters", &[])?],
                )?
                .is_truthy(),
    ))
}

/// `getCriteria()`.
fn get_criteria(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
    let default_criteria = php::array_map(&[
        &php::closure(move |args| {
            let filter = &args[0];
            filter.call("getCriteria", &[])
        }),
        &this.call(
            "getFiltersDefaultCriteria",
            &[&grid.call("getFilters", &[])?],
        )?,
    ])?;
    let criteria = parameters.call("get", &[&Value::from("criteria"), &default_criteria])?;
    if !php::is_array(&[&criteria])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[&Value::from("The \"criteria\" parameter must be an array.")],
        )?);
    }
    Ok(criteria)
}

/// `getFiltersDefaultCriteria()`.
fn get_filters_default_criteria(_: &Value, args: &[Value]) -> Outcome {
    let filters = &args[0];
    php::array_filter(&[
        filters,
        &php::closure(move |args| {
            let filter = &args[0];
            Ok(Value::from(!filter.call("getCriteria", &[])?.is_null()))
        }),
    ])
}
