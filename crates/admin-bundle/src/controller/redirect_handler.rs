//! `RedirectHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller/RedirectHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Controller\RedirectHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\RedirectHandlerInterface"])
        .import(&[
            r"Sylius\Bundle\GridBundle\Storage\FilterStorageInterface",
            r"Sylius\Bundle\ResourceBundle\Controller\RedirectHandlerInterface",
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private RedirectHandlerInterface $decoratedRedirectHandler")
        .property("private FilterStorageInterface $filterStorage")
        .method(
            "__construct(\
                 RedirectHandlerInterface $decoratedRedirectHandler, FilterStorageInterface \
                 $filterStorage)",
            constructor,
        )
        .method(
            "redirectToResource(\
                 RequestConfiguration $configuration, ResourceInterface $resource): Response",
            redirect_to_resource,
        )
        .method(
            "redirectToIndex(\
                 RequestConfiguration $configuration, ?ResourceInterface $resource = null): \
                 Response",
            redirect_to_index,
        )
        .method(
            "redirectToRoute(\
                 RequestConfiguration $configuration, string $route, array $parameters = []): \
                 Response",
            redirect_to_route,
        )
        .method(
            "redirect(\
                 RequestConfiguration $configuration, string $url, int $status = 302): \
                 Response",
            redirect,
        )
        .method(
            "redirectToReferer(RequestConfiguration $configuration): Response",
            redirect_to_referer,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedRedirectHandler", args[0].clone())?;
    this.set("filterStorage", args[1].clone())?;
    Ok(Value::Null)
}

/// `redirectToResource()`.
fn redirect_to_resource(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    this.get("decoratedRedirectHandler")?
        .call("redirectToResource", &[configuration, resource])
}

/// `redirectToIndex()`.
fn redirect_to_index(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    this.get("decoratedRedirectHandler")?.call(
        "redirectToRoute",
        &[
            configuration,
            &php::strval(&configuration.call("getRedirectRoute", &[&Value::from("index")])?)?,
            &php::array_merge(&[
                &configuration.call("getRedirectParameters", &[resource])?,
                &this.get("filterStorage")?.call("all", &[])?,
            ])?,
        ],
    )
}

/// `redirectToRoute()`.
fn redirect_to_route(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let route = &args[1];
    let parameters = &args[2];
    this.get("decoratedRedirectHandler")?
        .call("redirectToRoute", &[configuration, route, parameters])
}

/// `redirect()`.
fn redirect(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let url = &args[1];
    let status = &args[2];
    this.get("decoratedRedirectHandler")?
        .call("redirect", &[configuration, url, status])
}

/// `redirectToReferer()`.
fn redirect_to_referer(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    this.get("decoratedRedirectHandler")?
        .call("redirectToReferer", &[configuration])
}
