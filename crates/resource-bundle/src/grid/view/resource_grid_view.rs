//! `ResourceGridView`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/View/ResourceGridView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Grid\View\GridView")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Parameters",
            r"Sylius\Resource\Metadata\MetadataInterface",
        ])
        .property("private MetadataInterface $metadata")
        .property("private RequestConfiguration $requestConfiguration")
        .method(
            "__construct(\
                 $data, Grid $gridDefinition, Parameters $parameters, MetadataInterface \
                 $resourceMetadata, RequestConfiguration $requestConfiguration)",
            constructor,
        )
        .getter("getMetadata(): MetadataInterface", "metadata")
        .getter(
            "getRequestConfiguration(): RequestConfiguration",
            "requestConfiguration",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let grid_definition = &args[1];
    let parameters = &args[2];
    let resource_metadata = &args[3];
    let request_configuration = &args[4];
    this.call_of(
        r"Sylius\Component\Grid\View\GridView",
        "__construct",
        &[data, grid_definition, parameters],
    )?;
    this.set("metadata", resource_metadata.clone())?;
    this.set("requestConfiguration", request_configuration.clone())?;
    Ok(Value::Null)
}
