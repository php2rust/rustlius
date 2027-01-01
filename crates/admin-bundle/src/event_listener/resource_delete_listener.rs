//! `ResourceDeleteListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener/ResourceDeleteListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\EventListener\ResourceDeleteListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpKernel\Event\ExceptionEvent",
        ])
        .method(
            "onResourceDelete(ExceptionEvent $event): void",
            on_resource_delete,
        )
        .method(
            "private getResourceNameFromRoute(string $route): string",
            get_resource_name_from_route,
        )
        .method(
            "private isMethodDelete(Request $request): bool",
            is_method_delete,
        )
        .method(
            "private isSyliusRoute(string $route): bool",
            is_sylius_route,
        )
        .method(
            "private isAdminSection(array $syliusParameters): bool",
            is_admin_section,
        )
        .register();
}

/// `onResourceDelete()`.
fn on_resource_delete(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let exception = event.call("getThrowable", &[])?;
    if !exception.is_a(r"Doctrine\DBAL\Exception\ForeignKeyConstraintViolationException") {
        return Ok(Value::Null);
    }
    if !event.call("isMainRequest", &[])?.is_truthy()
        || !same(
            &Value::from("html"),
            &event
                .call("getRequest", &[])?
                .call("getRequestFormat", &[])?,
        )
    {
        return Ok(Value::Null);
    }
    let event_request = event.call("getRequest", &[])?;
    let request_attributes = event_request.get("attributes")?;
    let original_route =
        request_attributes.call("get", &[&Value::from("_route"), &Value::from("")])?;
    if !this.call("isMethodDelete", &[&event_request])?.is_truthy()
        || !this.call("isSyliusRoute", &[&original_route])?.is_truthy()
        || !this
            .call(
                "isAdminSection",
                &[&request_attributes.call(
                    "get",
                    &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
                )?],
            )?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    let resource_name = this.call("getResourceNameFromRoute", &[&original_route])?;
    if request_attributes
        .call("get", &[&Value::from("_controller")])?
        .is_null()
    {
        return Ok(Value::Null);
    }
    Err(php::exception(
        r"Sylius\Component\Core\Exception\ResourceDeleteException",
        &[&resource_name],
    )?)
}

/// `getResourceNameFromRoute()`.
fn get_resource_name_from_route(_: &Value, args: &[Value]) -> Outcome {
    let mut route = args[0].clone();
    route = php::str_replace(&[&Value::from("_bulk"), &Value::from(""), &route])?;
    let route_array = php::explode(&[&Value::from("_"), &route])?;
    let route_array_without_action = php::array_slice(&[
        &route_array,
        &Value::from(0),
        &ops::sub(&php::count(&[&route_array])?, &Value::from(1))?,
    ])?;
    let route_array_without_prefixes =
        php::array_slice(&[&route_array_without_action, &Value::from(2)])?;
    php::trim(&[&php::implode(&[
        &Value::from(" "),
        &route_array_without_prefixes,
    ])?])
}

/// `isMethodDelete()`.
fn is_method_delete(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(same(
        &Value::from("DELETE"),
        &request.call("getMethod", &[])?,
    )))
}

/// `isSyliusRoute()`.
fn is_sylius_route(_: &Value, args: &[Value]) -> Outcome {
    let route = &args[0];
    php::str_starts_with(&[route, &Value::from("sylius")])
}

/// `isAdminSection()`.
fn is_admin_section(_: &Value, args: &[Value]) -> Outcome {
    let sylius_parameters = &args[0];
    Ok(Value::from(
        php::array_key_exists(&[&Value::from("section"), sylius_parameters])?.is_truthy()
            && same(
                &Value::from("admin"),
                &sylius_parameters.item(&Value::from("section"))?,
            ),
    ))
}
