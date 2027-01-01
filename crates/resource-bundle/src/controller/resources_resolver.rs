//! `ResourcesResolver`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ResourcesResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ResourcesResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourcesResolverInterface"])
        .import(&[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
        .method(
            "getResources(\
                 RequestConfiguration $requestConfiguration, RepositoryInterface $repository)",
            get_resources,
        )
        .register();
}

/// `getResources()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get_resources(_: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let mut repository = args[1].clone();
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
    if request_configuration.call("isFilterable", &[])?.is_truthy() {
        criteria = request_configuration.call("getCriteria", &[])?;
    }
    let mut sorting = Value::from(PhpArray::new());
    if request_configuration.call("isSortable", &[])?.is_truthy() {
        sorting = request_configuration.call("getSorting", &[])?;
    }
    if request_configuration.call("isPaginated", &[])?.is_truthy() {
        return repository.call("createPaginator", &[&criteria, &sorting]);
    }
    repository.call(
        "findBy",
        &[
            &criteria,
            &sorting,
            &request_configuration.call("getLimit", &[])?,
        ],
    )
}
