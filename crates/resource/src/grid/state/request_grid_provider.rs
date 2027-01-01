//! `RequestGridProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Grid/State/RequestGridProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Grid\State\RequestGridProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Component\Grid\Provider\GridProviderInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Grid\View\Factory\GridViewFactoryInterface",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ?GridViewFactoryInterface $gridViewFactory")
        .property("private ?GridProviderInterface $gridProvider")
        .method(
            "__construct(\
                 ?GridViewFactoryInterface $gridViewFactory = null, ?GridProviderInterface \
                 $gridProvider = null)",
            constructor,
        )
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .method(
            "private resolveMaxPerPage(?int $requestLimit, array $gridLimits = []): int",
            resolve_max_per_page,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("gridViewFactory", args[0].clone())?;
    this.set("gridProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    if this.get("gridViewFactory")?.is_null() || this.get("gridProvider")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use a grid if Sylius Grid Bundle is not available. Try running \
                 \"composer require sylius/grid-bundle\".",
            )],
        )?);
    }
    if !operation.is_a(r"Sylius\Resource\Metadata\GridAwareOperationInterface") {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from("You can not use a grid if your operation does not implement \"%s\"."),
                &Value::from(r"Sylius\Resource\Metadata\GridAwareOperationInterface"),
            ])?],
        )?);
    }
    let grid = operation.call("getGrid", &[])?;
    if grid.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from(
                    "Operation has no grid, so you cannot use this provider for operation \"%s\"",
                ),
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if request.is_null() {
        return Ok(Value::Null);
    }
    let grid_definition = this.get("gridProvider")?.call("get", &[&grid])?;
    let grid_configuration = grid_definition.call("getDriverConfiguration", &[])?;
    let parameters = request.get("query")?.call("all", &[])?;
    let grid_view = this.get("gridViewFactory")?.call(
        "create",
        &[
            &grid_definition,
            context,
            &construct(r"Sylius\Component\Grid\Parameters", &[&parameters])?,
            &grid_configuration,
        ],
    )?;
    let data = grid_view.call("getData", &[])?;
    if data.is_a(r"Pagerfanta\Pagerfanta") {
        let current_page = request
            .get("query")?
            .call("getInt", &[&Value::from("page"), &Value::from(1)])?;
        data.call("setCurrentPage", &[&current_page])?;
        let max_per_page = this.call(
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
                &grid_definition.call("getLimits", &[])?,
            ],
        )?;
        data.call("setMaxPerPage", &[&max_per_page])?;
    }
    Ok(grid_view)
}

/// `resolveMaxPerPage()`.
fn resolve_max_per_page(_: &Value, args: &[Value]) -> Outcome {
    let request_limit = &args[0];
    let grid_limits = &args[1];
    if request_limit.is_null() {
        let first_grid_limit = php::reset(&[grid_limits])?;
        return Ok(if same(&Value::from(false), &first_grid_limit) {
            Value::from(10)
        } else {
            first_grid_limit.clone()
        });
    }
    if grid_limits.is_truthy() {
        let max_grid_limit = php::max(&[grid_limits])?;
        return php::min(&[request_limit, &max_grid_limit]);
    }
    Ok(request_limit.clone())
}
