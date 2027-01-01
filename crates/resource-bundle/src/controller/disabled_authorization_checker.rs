//! `DisabledAuthorizationChecker`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/DisabledAuthorizationChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\DisabledAuthorizationChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\AuthorizationCheckerInterface"])
        .method(
            "isGranted(RequestConfiguration $configuration, string $permission): bool",
            is_granted,
        )
        .register();
}

/// `isGranted()`.
fn is_granted(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}
