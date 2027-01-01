//! `SingleResourceProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/SingleResourceProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\SingleResourceProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\SingleResourceProviderInterface"])
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .method(
            "get(\
                 RequestConfiguration $requestConfiguration, RepositoryInterface $repository): \
                 ?ResourceInterface",
            get,
        )
        .register();
}

/// `get()`.
fn get(_: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let mut repository = args[1].clone();
    let resource;
    let mut method = request_configuration.call("getRepositoryMethod", &[])?;
    if !method.is_null() {
        if php::is_array(&[&method])?.is_truthy() && same(&Value::from(2), &php::count(&[&method])?)
        {
            repository = method.item(&Value::from(0))?;
            method = method.item(&Value::from(1))?;
        }
        let arguments =
            php::array_values(&[&request_configuration.call("getRepositoryArguments", &[])?])?;
        return repository.call(
            &method.text()?,
            &php::values(&arguments)?.iter().collect::<Vec<_>>(),
        );
    }
    let mut criteria = Value::from(PhpArray::new());
    let request = request_configuration.call("getRequest", &[])?;
    if request
        .get("attributes")?
        .call("has", &[&Value::from("id")])?
        .is_truthy()
    {
        resource = repository.call(
            "find",
            &[&request
                .get("attributes")?
                .call("get", &[&Value::from("id")])?],
        )?;
        return Ok(resource);
    }
    if request
        .get("attributes")?
        .call("has", &[&Value::from("slug")])?
        .is_truthy()
    {
        criteria = Value::from(
            php_array!["slug" => request.get("attributes")?.call("get", &[&Value::from("slug")])?],
        );
    }
    criteria = php::array_merge(&[&criteria, &request_configuration.call("getCriteria", &[])?])?;
    resource = repository.call("findOneBy", &[&criteria])?;
    Ok(resource)
}
