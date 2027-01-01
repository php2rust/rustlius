//! The services that keep a customer on the right page of the checkout.
//!
//! Upstream: sylius/shop-bundle DependencyInjection/SyliusShopExtension.php

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// `configureCheckoutResolverIfNeeded()`.
pub fn define(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let matcher = || {
        Value::from(Definition::new(
            Some("Symfony\\Component\\HttpFoundation\\RequestMatcher\\PathRequestMatcher"),
            php_array![config::get(config, "pattern").clone()],
        ))
    };
    let resolver = Definition::new(
        Some("Sylius\\Bundle\\CoreBundle\\Checkout\\CheckoutResolver"),
        php_array![
            reference("sylius.context.cart"),
            reference("sylius.router.checkout_state"),
            matcher(),
            reference("sylius_abstraction.state_machine"),
        ],
    );
    resolver.add_tag("kernel.event_subscriber", PhpArray::new());
    container.set_definition("sylius.resolver.checkout", resolver)?;
    let listener = Definition::new(
        Some("Sylius\\Bundle\\CoreBundle\\Checkout\\CheckoutRedirectListener"),
        php_array![
            reference("request_stack"),
            reference("sylius.router.checkout_state"),
            matcher(),
        ],
    );
    for event in ["post_address", "post_select_shipping", "post_payment"] {
        listener.add_tag(
            "kernel.event_listener",
            php_array![
                "event" => format!("sylius.order.{event}"),
                "method" => "handleCheckoutRedirect",
            ],
        );
    }
    container.set_definition("sylius.listener.checkout_redirect", listener)?;
    let router = Definition::new(
        Some("Sylius\\Bundle\\CoreBundle\\Checkout\\CheckoutStateUrlGenerator"),
        php_array![
            reference("router"),
            config::get(config, "route_map").clone(),
        ],
    );
    container.set_definition("sylius.router.checkout_state", router)?;
    Ok(())
}
