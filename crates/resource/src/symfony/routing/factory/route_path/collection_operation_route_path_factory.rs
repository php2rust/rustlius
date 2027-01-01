//! `CollectionOperationRoutePathFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Factory/RoutePath/CollectionOperationRoutePathFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\Routing\Factory\RoutePath\CollectionOperationRoutePathFactory";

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
    if operation.is_a(r"Sylius\Resource\Metadata\CollectionOperationInterface") {
        let path = {
            let subject = short_name.clone();
            if same(&subject, &Value::from("index"))
                || same(&subject, &Value::from("get_collection"))
            {
                "".into()
            } else {
                php::concat(&[&Value::from("/"), &short_name])?
            }
        };
        return php::sprintf(&[&Value::from("%s%s"), root_path, &path]);
    }
    this.get("decorated")?
        .call("createRoutePath", &[operation, root_path])
}
