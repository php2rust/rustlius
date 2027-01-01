//! `GridViewFactory`.
//!
//! Upstream: sylius/grid-bundle/src/Component/View/GridViewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\View\GridViewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\View\GridViewFactoryInterface"])
        .import(&[
            r"Sylius\Component\Grid\Data\DataProviderInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private DataProviderInterface $dataProvider")
        .setter(
            "__construct(DataProviderInterface $dataProvider)",
            "dataProvider",
        )
        .method(
            "create(Grid $grid, Parameters $parameters): GridViewInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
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
