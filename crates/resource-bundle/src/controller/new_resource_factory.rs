//! `NewResourceFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/NewResourceFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\NewResourceFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\NewResourceFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .method(
            "create(\
                 RequestConfiguration $requestConfiguration, FactoryInterface $factory): \
                 ResourceInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let mut factory = args[1].clone();
    let mut method = request_configuration.call("getFactoryMethod", &[])?;
    if method.is_null() {
        let resource = factory.call("createNew", &[])?;
        return Ok(resource);
    }
    if php::is_array(&[&method])?.is_truthy() && same(&Value::from(2), &php::count(&[&method])?) {
        factory = method.item(&Value::from(0))?;
        method = method.item(&Value::from(1))?;
    }
    let arguments = php::array_values(&[&request_configuration.call("getFactoryArguments", &[])?])?;
    factory.call(
        &method.text()?,
        &php::values(&arguments)?.iter().collect::<Vec<_>>(),
    )
}
