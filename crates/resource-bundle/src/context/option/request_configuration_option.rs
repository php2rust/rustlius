//! `RequestConfigurationOption`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Context/Option/RequestConfigurationOption.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Context\Option\RequestConfigurationOption";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration"])
        .property("private RequestConfiguration $requestConfiguration")
        .method(
            "__construct(RequestConfiguration $requestConfiguration)",
            constructor,
        )
        .getter(
            "requestConfiguration(): RequestConfiguration",
            "requestConfiguration",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestConfiguration", args[0].clone())?;
    Ok(Value::Null)
}
