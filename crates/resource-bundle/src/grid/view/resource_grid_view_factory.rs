//! `ResourceGridViewFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/View/ResourceGridViewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridViewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridViewFactoryInterface"])
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Controller\ParametersParserInterface",
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Component\Grid\Data\DataProviderInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Resource\Metadata\MetadataInterface",
        ])
        .property("private DataProviderInterface $dataProvider")
        .property("private ParametersParserInterface $parametersParser")
        .method(
            "__construct(\
                 DataProviderInterface $dataProvider, ParametersParserInterface \
                 $parametersParser)",
            constructor,
        )
        .method(
            "create(\
                 Grid $grid, Parameters $parameters, MetadataInterface $metadata, \
                 RequestConfiguration $requestConfiguration): ResourceGridView",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data_provider = &args[0];
    let parameters_parser = &args[1];
    this.set("dataProvider", data_provider.clone())?;
    this.set("parametersParser", parameters_parser.clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let parameters = &args[1];
    let metadata = &args[2];
    let request_configuration = &args[3];
    let driver_configuration = grid.call("getDriverConfiguration", &[])?;
    let request = request_configuration.call("getRequest", &[])?;
    grid.call(
        "setDriverConfiguration",
        &[&this
            .get("parametersParser")?
            .call("parseRequestValues", &[&driver_configuration, &request])?],
    )?;
    construct(
        r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridView",
        &[
            &this
                .get("dataProvider")?
                .call("getData", &[grid, parameters])?,
            grid,
            parameters,
            metadata,
            request_configuration,
        ],
    )
}
