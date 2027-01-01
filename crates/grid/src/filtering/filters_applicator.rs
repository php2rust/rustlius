//! `FiltersApplicator`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filtering/FiltersApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filtering\FiltersApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Filtering\FiltersApplicatorInterface"])
        .import(&[
            r"Sylius\Component\Grid\Data\DataSourceInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
        ])
        .property("private ServiceRegistryInterface $filtersRegistry")
        .property("private FiltersCriteriaResolverInterface $criteriaResolver")
        .method(
            "__construct(\
                 ServiceRegistryInterface $filtersRegistry, FiltersCriteriaResolverInterface \
                 $criteriaResolver)",
            constructor,
        )
        .method(
            "apply(DataSourceInterface $dataSource, Grid $grid, Parameters $parameters): void",
            apply,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filters_registry = &args[0];
    let criteria_resolver = &args[1];
    this.set("filtersRegistry", filters_registry.clone())?;
    this.set("criteriaResolver", criteria_resolver.clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let data_source = &args[0];
    let grid = &args[1];
    let parameters = &args[2];
    if !this
        .get("criteriaResolver")?
        .call("hasCriteria", &[grid, parameters])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let criteria = this
        .get("criteriaResolver")?
        .call("getCriteria", &[grid, parameters])?;
    for (name, data) in criteria.pairs()? {
        if !grid.call("hasFilter", &[&name])?.is_truthy() {
            continue;
        }
        let grid_filter = grid.call("getFilter", &[&name])?;
        let filter = this
            .get("filtersRegistry")?
            .call("get", &[&grid_filter.call("getType", &[])?])?;
        filter.call(
            "apply",
            &[
                data_source,
                &name,
                &data,
                &grid_filter.call("getOptions", &[])?,
            ],
        )?;
    }
    Ok(Value::Null)
}
