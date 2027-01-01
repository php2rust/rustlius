//! `RoutesAttributesLoader`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Routing/RoutesAttributesLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Routing\RoutesAttributesLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Bundle\FrameworkBundle\Routing\RouteLoaderInterface"])
        .import(&[
            r"Sylius\Resource\Symfony\Routing\Factory\AttributesOperationRouteFactoryInterface",
            r"Symfony\Component\Routing\RouteCollection",
        ])
        .property("private array $mapping")
        .property("private RouteAttributesFactoryInterface $routesAttributesFactory")
        .property(
            "private AttributesOperationRouteFactoryInterface $attributesOperationRouteFactory",
        )
        .method(
            "__construct(\
                 array $mapping, RouteAttributesFactoryInterface $routesAttributesFactory, \
                 AttributesOperationRouteFactoryInterface $attributesOperationRouteFactory)",
            constructor,
        )
        .method("__invoke(): RouteCollection", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("mapping", args[0].clone())?;
    this.set("routesAttributesFactory", args[1].clone())?;
    this.set("attributesOperationRouteFactory", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, _: &[Value]) -> Outcome {
    let route_collection = construct(r"Symfony\Component\Routing\RouteCollection", &[])?;
    let paths = match this.get("mapping")?.item(&Value::from("paths"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    for (_, reflection_class) in call_static(
        r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator",
        "getReflectionClassesFromDirectories",
        &[&paths],
    )?
    .pairs()?
    {
        let class_name = reflection_class.call("getName", &[])?;
        this.get("routesAttributesFactory")?
            .call("createRouteForClass", &[&route_collection, &class_name])?;
        this.get("attributesOperationRouteFactory")?
            .call("createRouteForClass", &[&route_collection, &class_name])?;
    }
    Ok(route_collection)
}
