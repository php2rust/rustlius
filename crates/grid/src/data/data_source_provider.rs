//! `DataSourceProvider`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Data/DataSourceProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Data\DataSourceProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Data\DataSourceProviderInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
        ])
        .property("private ServiceRegistryInterface $driversRegistry")
        .setter(
            "__construct(ServiceRegistryInterface $driversRegistry)",
            "driversRegistry",
        )
        .method(
            "getDataSource(Grid $grid, Parameters $parameters): DataSourceInterface",
            get_data_source,
        )
        .register();
}

/// `getDataSource()`.
fn get_data_source(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
    let driver_name = grid.call("getDriver", &[])?;
    if !this
        .get("driversRegistry")?
        .call("has", &[&driver_name])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Grid\Data\UnsupportedDriverException",
            &[&driver_name],
        )?);
    }
    let driver = this.get("driversRegistry")?.call("get", &[&driver_name])?;
    driver.call(
        "getDataSource",
        &[&grid.call("getDriverConfiguration", &[])?, parameters],
    )
}
