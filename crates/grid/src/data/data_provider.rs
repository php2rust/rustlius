//! `DataProvider`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Data/DataProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Data\DataProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Data\DataProviderInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Filtering\FiltersApplicatorInterface",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Component\Grid\Sorting\SorterInterface",
        ])
        .property("private DataSourceProviderInterface $dataSourceProvider")
        .property("private FiltersApplicatorInterface $filtersApplicator")
        .property("private SorterInterface $sorter")
        .method(
            "__construct(\
                 DataSourceProviderInterface $dataSourceProvider, FiltersApplicatorInterface \
                 $filtersApplicator, SorterInterface $sorter)",
            constructor,
        )
        .method("getData(Grid $grid, Parameters $parameters)", get_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data_source_provider = &args[0];
    let filters_applicator = &args[1];
    let sorter = &args[2];
    this.set("dataSourceProvider", data_source_provider.clone())?;
    this.set("filtersApplicator", filters_applicator.clone())?;
    this.set("sorter", sorter.clone())?;
    Ok(Value::Null)
}

/// `getData()`.
fn get_data(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
    let data_source = this
        .get("dataSourceProvider")?
        .call("getDataSource", &[grid, parameters])?;
    this.get("filtersApplicator")?
        .call("apply", &[&data_source, grid, parameters])?;
    this.get("sorter")?
        .call("sort", &[&data_source, grid, parameters])?;
    data_source.call("getData", &[parameters])
}
