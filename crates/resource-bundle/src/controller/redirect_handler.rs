//! `RedirectHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/RedirectHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\RedirectHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\RedirectHandlerInterface"])
        .import(&[
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private RouterInterface $router")
        .setter("__construct(RouterInterface $router)", "router")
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

/// `redirectToResource()`.
fn redirect_to_resource(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    match php::attempt(|| {
        this.call(
            "redirectToRoute",
            &[
                configuration,
                &php::strval(&configuration.call("getRedirectRoute", &[&Value::from("show")])?)?,
                &configuration.call("getRedirectParameters", &[resource])?,
            ],
        )
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Routing\Exception\RouteNotFoundException"],
            ) =>
        {
            this.call(
                "redirectToRoute",
                &[
                    configuration,
                    &php::strval(
                        &configuration.call("getRedirectRoute", &[&Value::from("index")])?,
                    )?,
                    &configuration.call("getRedirectParameters", &[resource])?,
                ],
            )
        }
        Err(thrown) => Err(thrown),
    }
}

/// `redirectToIndex()`.
fn redirect_to_index(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    this.call(
        "redirectToRoute",
        &[
            configuration,
            &php::strval(&configuration.call("getRedirectRoute", &[&Value::from("index")])?)?,
            &configuration.call("getRedirectParameters", &[resource])?,
        ],
    )
}

/// `redirectToRoute()`.
fn redirect_to_route(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let route = &args[1];
    let parameters = &args[2];
    if same(&Value::from("referer"), route) {
        return this.call("redirectToReferer", &[configuration]);
    }
    this.call(
        "redirect",
        &[
            configuration,
            &this.get("router")?.call("generate", &[route, parameters])?,
        ],
    )
}

/// `redirect()`.
fn redirect(_: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let url = &args[1];
    let status = &args[2];
    if configuration.call("isHeaderRedirection", &[])?.is_truthy() {
        return construct(
            r"Symfony\Component\HttpFoundation\Response",
            &[
                &Value::from(""),
                &Value::from(200),
                &Value::from(
                    php_array!["X-SYLIUS-LOCATION" => php::concat(&[url, &configuration.call("getRedirectHash", &[])?])?],
                ),
            ],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[
            &php::concat(&[url, &configuration.call("getRedirectHash", &[])?])?,
            status,
        ],
    )
}

/// `redirectToReferer()`.
fn redirect_to_referer(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    this.call(
        "redirect",
        &[
            configuration,
            &php::strval(&configuration.call("getRedirectReferer", &[])?)?,
        ],
    )
}
