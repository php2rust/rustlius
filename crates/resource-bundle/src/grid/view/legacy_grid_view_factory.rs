//! `LegacyGridViewFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/View/LegacyGridViewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\View\LegacyGridViewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Grid\View\Factory\GridViewFactoryInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Component\Grid\View\GridView",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Grid\View\Factory\GridViewFactoryInterface",
        ])
        .property("private ResourceGridViewFactoryInterface $resourceGridViewFactory")
        .property("private GridViewFactoryInterface $decorated")
        .method(
            "__construct(\
                 ResourceGridViewFactoryInterface $resourceGridViewFactory, \
                 GridViewFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "create(\
                 Grid $grid, Context $context, Parameters $parameters, array \
                 $driverConfiguration): ResourceGridView|GridView",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceGridViewFactory", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let context = &args[1];
    let parameters = &args[2];
    let driver_configuration = &args[3];
    let request_configuration = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Bundle\ResourceBundle\Context\Option\RequestConfigurationOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("requestConfiguration", &[])?,
    };
    let metadata = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\MetadataOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("metadata", &[])?,
    };
    if request_configuration.is_null() || metadata.is_null() {
        return this
            .get("decorated")?
            .call("create", &[grid, context, parameters, driver_configuration]);
    }
    this.get("resourceGridViewFactory")?.call(
        "create",
        &[grid, parameters, &metadata, &request_configuration],
    )
}
