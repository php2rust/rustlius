//! `ResourceLoader`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Loader/ResourceLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Routing\Loader\ResourceLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Symfony\Bundle\FrameworkBundle\Routing\RouteLoaderInterface"])
.import(&[r"Sylius\Resource\Metadata\Resource\Factory\ResourceClassListFactoryInterface", r"Sylius\Resource\Symfony\Routing\Factory\Resource\ResourceRouteCollectionFactoryInterface", r"Symfony\Component\Routing\RouteCollection"])
.property("private readonly ResourceClassListFactoryInterface $resourceClassListFactory")
.property("private readonly ResourceRouteCollectionFactoryInterface $resourceRouteCollectionFactory")
.method("__construct(\
                 ResourceClassListFactoryInterface $resourceClassListFactory, \
                 ResourceRouteCollectionFactoryInterface $resourceRouteCollectionFactory)", constructor)
.method("__invoke(): RouteCollection", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceClassListFactory", args[0].clone())?;
    this.set("resourceRouteCollectionFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, _: &[Value]) -> Outcome {
    let route_collection = construct(r"Symfony\Component\Routing\RouteCollection", &[])?;
    let resource_classes = this.get("resourceClassListFactory")?.call("create", &[])?;
    for (_, class) in resource_classes.pairs()? {
        route_collection.call(
            "addCollection",
            &[&this
                .get("resourceRouteCollectionFactory")?
                .call("createRouteCollectionForClass", &[&class])?],
        )?;
    }
    Ok(route_collection)
}
