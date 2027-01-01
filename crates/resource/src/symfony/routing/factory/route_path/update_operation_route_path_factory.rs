//! `UpdateOperationRoutePathFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Factory/RoutePath/UpdateOperationRoutePathFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\Routing\Factory\RoutePath\UpdateOperationRoutePathFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Symfony\Routing\Factory\RoutePath\OperationRoutePathFactoryInterface",
        ])
        .import(&[r"Sylius\Resource\Metadata\HttpOperation"])
        .property("private OperationRoutePathFactoryInterface $decorated")
        .method(
            "__construct(OperationRoutePathFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "createRoutePath(HttpOperation $operation, string $rootPath): string",
            create_route_path,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    Ok(Value::Null)
}

/// `createRoutePath()`.
fn create_route_path(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let root_path = &args[1];
    let short_name = operation.call("getShortName", &[])?;
    let identifier = match match operation.call("getResource", &[])? {
        Value::Null => Value::Null,
        object => object.call("getIdentifier", &[])?,
    } {
        Value::Null => "id".into(),
        value => value,
    };
    if operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface") {
        let path = {
            let subject = short_name.clone();
            if same(&subject, &Value::from("update")) {
                "/edit".into()
            } else if same(&subject, &Value::from("put")) || same(&subject, &Value::from("patch")) {
                "".into()
            } else {
                php::concat(&[&Value::from("/"), &short_name])?
            }
        };
        return php::sprintf(&[&Value::from("%s/{%s}%s"), root_path, &identifier, &path]);
    }
    this.get("decorated")?
        .call("createRoutePath", &[operation, root_path])
}
