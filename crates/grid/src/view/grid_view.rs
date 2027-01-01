//! `GridView`.
//!
//! Upstream: sylius/grid-bundle/src/Component/View/GridView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\View\GridView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\View\GridViewInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private $data")
        .property("private Grid $definition")
        .property("private Parameters $parameters")
        .method(
            "__construct($data, Grid $definition, Parameters $parameters)",
            constructor,
        )
        .getter("getData()", "data")
        .getter("getDefinition(): Grid", "definition")
        .getter("getParameters(): Parameters", "parameters")
        .method(
            "getSortingOrder(string $fieldName): ?string",
            get_sorting_order,
        )
        .method("isSortedBy(string $fieldName): bool", is_sorted_by)
        .method(
            "private getCurrentlySortedBy(): array",
            get_currently_sorted_by,
        )
        .method(
            "private assertFieldIsSortable(string $fieldName): void",
            assert_field_is_sortable,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let definition = &args[1];
    let parameters = &args[2];
    this.set("data", data.clone())?;
    this.set("definition", definition.clone())?;
    this.set("parameters", parameters.clone())?;
    Ok(Value::Null)
}

/// `getSortingOrder()`.
fn get_sorting_order(this: &Value, args: &[Value]) -> Outcome {
    let field_name = &args[0];
    this.call("assertFieldIsSortable", &[field_name])?;
    let current_sorting = this.call("getCurrentlySortedBy", &[])?;
    if php::array_key_exists(&[field_name, &current_sorting])?.is_truthy() {
        return current_sorting.item(field_name);
    }
    let defined_sorting = this.get("definition")?.call("getSorting", &[])?;
    Ok(match php::reset(&[&defined_sorting])? {
        value if value.is_truthy() => value,
        _ => Value::Null,
    })
}

/// `isSortedBy()`.
fn is_sorted_by(this: &Value, args: &[Value]) -> Outcome {
    let field_name = &args[0];
    this.call("assertFieldIsSortable", &[field_name])?;
    if this
        .get("parameters")?
        .call("has", &[&Value::from("sorting")])?
        .is_truthy()
    {
        let sorting = this
            .get("parameters")?
            .call("get", &[&Value::from("sorting")])?;
        return php::array_key_exists(&[field_name, &sorting]);
    }
    let sorting_definition = this.call("getDefinition", &[])?.call("getSorting", &[])?;
    let mut sorted_fields = php::array_keys(&[&sorting_definition])?;
    Ok(Value::from(same(
        field_name,
        &php::array_shift(&mut sorted_fields, &[])?,
    )))
}

/// `getCurrentlySortedBy()`.
fn get_currently_sorted_by(this: &Value, _: &[Value]) -> Outcome {
    let default_sorting = this.get("definition")?.call("getSorting", &[])?;
    if !this
        .get("parameters")?
        .call("has", &[&Value::from("sorting")])?
        .is_truthy()
    {
        return Ok(default_sorting);
    }
    let sorting = this
        .get("parameters")?
        .call("get", &[&Value::from("sorting")])?;
    php::array_merge(&[&default_sorting, &sorting])
}

/// `assertFieldIsSortable()`.
fn assert_field_is_sortable(this: &Value, args: &[Value]) -> Outcome {
    let field_name = &args[0];
    assert::is_true(&[
        &this.get("definition")?.call("hasField", &[field_name])?,
        &php::sprintf(&[&Value::from("Field \"%s\" does not exist."), field_name])?,
    ])?;
    assert::is_true(&[
        &this
            .get("definition")?
            .call("getField", &[field_name])?
            .call("isSortable", &[])?,
        &php::sprintf(&[&Value::from("Field \"%s\" is not sortable."), field_name])?,
    ])?;
    Ok(Value::Null)
}
