//! `Sorter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Sorting/Sorter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Sorting\Sorter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Sorting\SorterInterface"])
        .import(&[
            r"Sylius\Component\Grid\Data\DataSourceInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Component\Grid\Validation\FieldValidatorInterface",
            r"Sylius\Component\Grid\Validation\SortingParametersValidatorInterface",
        ])
        .property("private SortingParametersValidatorInterface $sortingValidator")
        .property("private FieldValidatorInterface $fieldValidator")
        .method(
            "__construct(\
                 ?SortingParametersValidatorInterface $sortingValidator = null, \
                 ?FieldValidatorInterface $fieldValidator = null)",
            constructor,
        )
        .method(
            "sort(DataSourceInterface $dataSource, Grid $grid, Parameters $parameters): void",
            sort,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let sorting_validator = &args[0];
    let field_validator = &args[1];
    this.set(
        "sortingValidator",
        match sorting_validator.clone() {
            Value::Null => construct(
                r"Sylius\Component\Grid\Validation\SortingParametersValidator",
                &[],
            )?,
            value => value,
        },
    )?;
    this.set(
        "fieldValidator",
        match field_validator.clone() {
            Value::Null => construct(r"Sylius\Component\Grid\Validation\FieldValidator", &[])?,
            value => value,
        },
    )?;
    Ok(Value::Null)
}

/// `sort()`.
fn sort(this: &Value, args: &[Value]) -> Outcome {
    let data_source = &args[0];
    let grid = &args[1];
    let parameters = &args[2];
    let enabled_fields = grid.call("getFields", &[])?;
    let expression_builder = data_source.call("getExpressionBuilder", &[])?;
    let sorting = parameters.call(
        "get",
        &[&Value::from("sorting"), &grid.call("getSorting", &[])?],
    )?;
    if !php::is_array(&[&sorting])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[&Value::from("The \"sorting\" parameter must be an array.")],
        )?);
    }
    this.get("sortingValidator")?
        .call("validateSortingParameters", &[&sorting, &enabled_fields])?;
    for (field, order) in sorting.pairs()? {
        this.get("fieldValidator")?
            .call("validateFieldName", &[&field, &enabled_fields])?;
        let grid_field = grid.call("getField", &[&field])?;
        let property = grid_field.call("getSortable", &[])?;
        if !property.is_null() {
            expression_builder.call("addOrderBy", &[&property, &order])?;
        }
    }
    Ok(Value::Null)
}
