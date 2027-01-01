//! `Provider`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Data/Provider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Data\Provider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Data\DataProviderInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private ContainerInterface $locator")
        .property("private DataProviderInterface $decorated")
        .method(
            "__construct(ContainerInterface $locator, DataProviderInterface $decorated)",
            constructor,
        )
        .method("getData(Grid $grid, Parameters $parameters)", get_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
    Ok(Value::Null)
}

/// `getData()`.
fn get_data(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
    let provider = grid.call("getProvider", &[])?;
    if provider.is_null() {
        return this.get("decorated")?.call("getData", &[grid, parameters]);
    }
    if php::is_callable(&[&provider])?.is_truthy() {
        return provider.run(&[grid, parameters]);
    }
    if !this.get("locator")?.call("has", &[&provider])?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Provider \"%s\" not found on grid \"%s\""),
                &provider,
                &grid.call("getCode", &[])?,
            ])?],
        )?);
    }
    let provider_instance = this.get("locator")?.call("get", &[&provider])?;
    assert::is_instance_of(&[
        &provider_instance,
        &Value::from(r"Sylius\Component\Grid\Data\DataProviderInterface"),
    ])?;
    provider_instance.call("getData", &[grid, parameters])
}
