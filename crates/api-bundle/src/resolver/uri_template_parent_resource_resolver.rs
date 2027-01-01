//! `UriTemplateParentResourceResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Resolver/UriTemplateParentResourceResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Resolver\UriTemplateParentResourceResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ApiBundle\Resolver\UriTemplateParentResourceResolverInterface",
        ])
        .import(&[
            r"ApiPlatform\Metadata\HttpOperation",
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private EntityManagerInterface $entityManager")
        .method(
            "__construct(EntityManagerInterface $entityManager)",
            constructor,
        )
        .method(
            "resolve(\
                 ResourceInterface $item, HttpOperation $operation, array $context = []): \
                 ResourceInterface",
            resolve,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let operation = &args[1];
    let context = &args[2];
    if !context.item(&Value::from("uri_variables"))?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&Value::from(
                "Missing URI variables to resolve parent resource.",
            )],
        )?);
    }
    for (_, variable) in operation.call("getUriVariables", &[])?.pairs()? {
        let uri_variable_class = variable.call("getFromClass", &[])?;
        if uri_variable_class.is_null() {
            return Err(php::exception(
                "RuntimeException",
                &[&Value::from("URI variable class is not defined.")],
            )?);
        }
        if item.is_a(&uri_variable_class.text()?) {
            continue;
        }
        let parent_resource_repository = this
            .get("entityManager")?
            .call("getRepository", &[&variable.call("getFromClass", &[])?])?;
        let parent_item = parent_resource_repository.call("findOneBy", &[&Value::from(php_array!["code" => context.item(&Value::from("uri_variables"))?.item(&variable.call("getParameterName", &[])?)?])])?;
        if parent_item.is_null() {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
                &[&Value::from("Parent resource not found.")],
            )?);
        }
        return Ok(parent_item);
    }
    Err(php::exception(
        "RuntimeException",
        &[&Value::from("Any uri variable did not match.")],
    )?)
}
