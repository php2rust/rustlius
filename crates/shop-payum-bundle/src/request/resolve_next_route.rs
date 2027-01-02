//! `ResolveNextRoute`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Request/ResolveNextRoute.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Request\ResolveNextRoute";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Request\Generic")
        .implements(&[r"Sylius\Bundle\PayumBundle\Request\ResolveNextRouteInterface"])
        .property("private ?string $routeName = null")
        .property("private array $routeParameters = []")
        .getter("getRouteName(): ?string", "routeName")
        .setter("setRouteName(string $routeName): void", "routeName")
        .getter("getRouteParameters(): array", "routeParameters")
        .setter(
            "setRouteParameters(array $parameters): void",
            "routeParameters",
        )
        .register();
}
