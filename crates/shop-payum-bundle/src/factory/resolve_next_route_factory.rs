//! `ResolveNextRouteFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Factory/ResolveNextRouteFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Factory\ResolveNextRouteFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PayumBundle\Factory\ResolveNextRouteFactoryInterface"])
        .import(&[r"Sylius\Bundle\PayumBundle\Request\ResolveNextRouteInterface"])
        .method(
            "createNewWithModel(mixed $model): ResolveNextRouteInterface",
            create_new_with_model,
        )
        .register();
}

/// `createNewWithModel()`.
fn create_new_with_model(_: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    construct(
        r"Sylius\Bundle\PayumBundle\Request\ResolveNextRoute",
        &[model],
    )
}
