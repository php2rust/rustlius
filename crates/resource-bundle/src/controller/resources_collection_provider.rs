//! `ResourcesCollectionProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ResourcesCollectionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ResourcesCollectionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ResourceBundle\Controller\ResourcesCollectionProviderInterface",
        ])
        .import(&[
            r"Hateoas\Representation\Factory\PagerfantaFactory",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private ResourcesResolverInterface $resourcesResolver")
        .property("private ?PagerfantaFactory $pagerfantaRepresentationFactory")
        .method(
            "__construct(\
                 ResourcesResolverInterface $resourcesResolver, ?PagerfantaFactory \
                 $pagerfantaRepresentationFactory = null)",
            constructor,
        )
        .method(
            "get(RequestConfiguration $requestConfiguration, RepositoryInterface $repository)",
            get,
        )
        .method(
            "private resolveMaxPerPage(\
                 ?int $requestLimit, int $configurationLimit, array $gridLimits = []): int",
            resolve_max_per_page,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourcesResolver", args[0].clone())?;
    this.set("pagerfantaRepresentationFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `get()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let repository = &args[1];
    let paginator;
    let resources = this
        .get("resourcesResolver")?
        .call("getResources", &[request_configuration, repository])?;
    let mut pagination_limits = Value::from(PhpArray::new());
    if resources.is_a(r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridView") {
        paginator = resources.call("getData", &[])?;
        pagination_limits = resources
            .call("getDefinition", &[])?
            .call("getLimits", &[])?;
    } else {
        paginator = resources.clone();
    }
    if paginator.is_a(r"Pagerfanta\Pagerfanta") {
        let request = request_configuration.call("getRequest", &[])?;
        paginator.call(
            "setMaxPerPage",
            &[&this.call(
                "resolveMaxPerPage",
                &[
                    &if request
                        .get("query")?
                        .call("has", &[&Value::from("limit")])?
                        .is_truthy()
                    {
                        request
                            .get("query")?
                            .call("getInt", &[&Value::from("limit")])?
                    } else {
                        Value::Null
                    },
                    &request_configuration.call("getPaginationMaxPerPage", &[])?,
                    &pagination_limits,
                ],
            )?],
        )?;
        let current_page = php::intval(
            &request
                .get("query")?
                .call("get", &[&Value::from("page"), &Value::from("1")])?,
        );
        paginator.call("setCurrentPage", &[&current_page])?;
        paginator.call("getCurrentPageResults", &[])?;
        if !request_configuration
            .call("isHtmlRequest", &[])?
            .is_truthy()
        {
            if this.get("pagerfantaRepresentationFactory")?.is_null() {
                return Err(php::exception(
                    "LogicException",
                    &[&Value::from(
                        "The \"willdurand/hateoas-bundle\" must be installed and configured to render \
                 a resource collection on non-HTML request. Try running \"composer require \
                 willdurand/hateoas-bundle\"",
                    )],
                )?);
            }
            let route = construct(
                r"Hateoas\Configuration\Route",
                &[
                    &request
                        .get("attributes")?
                        .call("get", &[&Value::from("_route")])?,
                    &php::array_merge(&[
                        &request
                            .get("attributes")?
                            .call("get", &[&Value::from("_route_params")])?,
                        &request.get("query")?.call("all", &[])?,
                    ])?,
                ],
            )?;
            return this
                .get("pagerfantaRepresentationFactory")?
                .call("createRepresentation", &[&paginator, &route]);
        }
    }
    Ok(resources)
}

/// `resolveMaxPerPage()`.
fn resolve_max_per_page(_: &Value, args: &[Value]) -> Outcome {
    let request_limit = &args[0];
    let configuration_limit = &args[1];
    let grid_limits = &args[2];
    if request_limit.is_null() {
        return Ok(match php::reset(&[grid_limits])? {
            value if value.is_truthy() => value,
            _ => configuration_limit.clone(),
        });
    }
    if grid_limits.is_truthy() {
        let max_grid_limit = php::max(&[grid_limits])?;
        return Ok(if ops::less(&max_grid_limit, request_limit) {
            max_grid_limit.clone()
        } else {
            request_limit.clone()
        });
    }
    Ok(request_limit.clone())
}
