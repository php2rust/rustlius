//! `ResourcesResolver`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/Controller/ResourcesResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\Controller\ResourcesResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourcesResolverInterface"])
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Bundle\ResourceBundle\Controller\ResourcesResolverInterface",
            r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridViewFactoryInterface",
            r"Sylius\Component\Grid\Provider\GridProviderInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private ResourcesResolverInterface $decoratedResolver")
        .property("private GridProviderInterface $gridProvider")
        .property("private ResourceGridViewFactoryInterface $gridViewFactory")
        .method(
            "__construct(\
                 ResourcesResolverInterface $decoratedResolver, GridProviderInterface \
                 $gridProvider, ResourceGridViewFactoryInterface $gridViewFactory)",
            constructor,
        )
        .method(
            "getResources(\
                 RequestConfiguration $requestConfiguration, RepositoryInterface $repository)",
            get_resources,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let decorated_resolver = &args[0];
    let grid_provider = &args[1];
    let grid_view_factory = &args[2];
    this.set("decoratedResolver", decorated_resolver.clone())?;
    this.set("gridProvider", grid_provider.clone())?;
    this.set("gridViewFactory", grid_view_factory.clone())?;
    Ok(Value::Null)
}

/// `getResources()`.
fn get_resources(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let repository = &args[1];
    if !request_configuration.call("hasGrid", &[])?.is_truthy() {
        return this
            .get("decoratedResolver")?
            .call("getResources", &[request_configuration, repository]);
    }
    let grid_definition = this
        .get("gridProvider")?
        .call("get", &[&request_configuration.call("getGrid", &[])?])?;
    let request = request_configuration.call("getRequest", &[])?;
    let parameters = construct(
        r"Sylius\Component\Grid\Parameters",
        &[&request.get("query")?.call("all", &[])?],
    )?;
    let grid_view = this.get("gridViewFactory")?.call(
        "create",
        &[
            &grid_definition,
            &parameters,
            &request_configuration.call("getMetadata", &[])?,
            request_configuration,
        ],
    )?;
    if request_configuration
        .call("isHtmlRequest", &[])?
        .is_truthy()
    {
        return Ok(grid_view);
    }
    grid_view.call("getData", &[])
}
