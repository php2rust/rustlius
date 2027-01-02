//! `GetStatusFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Factory/GetStatusFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Factory\GetStatusFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PayumBundle\Factory\GetStatusFactoryInterface",
            r"Sylius\Bundle\PayumBundle\Factory\ModelAggregateRequestFactoryInterface",
        ])
        .import(&[r"Payum\Core\Request\GetStatusInterface"])
        .method(
            "createNewWithModel(mixed $model): GetStatusInterface",
            create_new_with_model,
        )
        .register();
}

/// `createNewWithModel()`.
fn create_new_with_model(_: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    construct(r"Sylius\Bundle\PayumBundle\Request\GetStatus", &[model])
}
