//! `ViewHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ViewHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ViewHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ViewHandlerInterface"])
        .import(&[
            r"FOS\RestBundle\View\ConfigurableViewHandlerInterface",
            r"FOS\RestBundle\View\View",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private ConfigurableViewHandlerInterface $restViewHandler")
        .method(
            "__construct(ConfigurableViewHandlerInterface $restViewHandler)",
            constructor,
        )
        .method(
            "handle(RequestConfiguration $requestConfiguration, View $view): Response",
            handle,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("restViewHandler", args[0].clone())?;
    Ok(Value::Null)
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let view = &args[1];
    if !request_configuration
        .call("isHtmlRequest", &[])?
        .is_truthy()
    {
        this.get("restViewHandler")?.call(
            "setExclusionStrategyGroups",
            &[
                &match request_configuration.call("getSerializationGroups", &[])? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
            ],
        )?;
        let version = request_configuration.call("getSerializationVersion", &[])?;
        if !version.is_null() {
            this.get("restViewHandler")?
                .call("setExclusionStrategyVersion", &[&version])?;
        }
        view.call("getContext", &[])?.call("enableMaxDepth", &[])?;
    }
    this.get("restViewHandler")?.call("handle", &[view])
}
