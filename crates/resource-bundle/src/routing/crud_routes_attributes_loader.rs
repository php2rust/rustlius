//! `CrudRoutesAttributesLoader`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Routing/CrudRoutesAttributesLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Routing\CrudRoutesAttributesLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Bundle\FrameworkBundle\Routing\RouteLoaderInterface"])
        .import(&[r"Symfony\Component\Routing\RouteCollection"])
        .property("private array $mapping")
        .property("private ResourceLoader $resourceLoader")
        .method(
            "__construct(array $mapping, ResourceLoader $resourceLoader)",
            constructor,
        )
        .method("__invoke(): RouteCollection", invoke)
        .method(
            "private addRoutesForSyliusCrudRoutesAttributes(\
                 RouteCollection $routeCollection, string $className): void",
            add_routes_for_sylius_crud_routes_attributes,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let mapping = &args[0];
    let resource_loader = &args[1];
    this.set("mapping", mapping.clone())?;
    this.set("resourceLoader", resource_loader.clone())?;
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
        this.call(
            "addRoutesForSyliusCrudRoutesAttributes",
            &[&route_collection, &class_name],
        )?;
    }
    Ok(route_collection)
}

/// `addRoutesForSyliusCrudRoutesAttributes()`.
fn add_routes_for_sylius_crud_routes_attributes(this: &Value, args: &[Value]) -> Outcome {
    let route_collection = &args[0];
    let class_name = &args[1];
    let mut attributes = call_static(
        r"Sylius\Resource\Reflection\ClassReflection",
        "getClassAttributes",
        &[
            class_name,
            &Value::from(r"Sylius\Resource\Annotation\SyliusCrudRoutes"),
        ],
    )?;
    attributes = php::array_merge(&[
        &attributes,
        &call_static(
            r"Sylius\Resource\Reflection\ClassReflection",
            "getClassAttributes",
            &[
                class_name,
                &Value::from(r"Sylius\Resource\Annotation\SyliusCrudRoutes"),
            ],
        )?,
    ])?;
    for (_, reflection_attribute) in attributes.pairs()? {
        let resource = call_static(
            r"Symfony\Component\Yaml\Yaml",
            "dump",
            &[&reflection_attribute.call("getArguments", &[])?],
        )?;
        let resource_route_collection = this.get("resourceLoader")?.call("load", &[&resource])?;
        route_collection.call("addCollection", &[&resource_route_collection])?;
    }
    Ok(Value::Null)
}
