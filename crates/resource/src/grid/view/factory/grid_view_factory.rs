//! `GridViewFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Grid/View/Factory/GridViewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Grid\View\Factory\GridViewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Grid\View\Factory\GridViewFactoryInterface"])
        .import(&[
            r"Sylius\Component\Grid\Data\DataProviderInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Component\Grid\View\GridView",
            r"Sylius\Resource\Context\Context",
        ])
        .property("private DataProviderInterface $dataProvider")
        .method(
            "__construct(DataProviderInterface $dataProvider)",
            constructor,
        )
        .method(
            "create(\
                 Grid $grid, Context $context, Parameters $parameters, array \
                 $driverConfiguration): GridView",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("dataProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[2];
    construct(
        r"Sylius\Component\Grid\View\GridView",
        &[
            &this
                .get("dataProvider")?
                .call("getData", &[grid, parameters])?,
            grid,
            parameters,
        ],
    )
}
