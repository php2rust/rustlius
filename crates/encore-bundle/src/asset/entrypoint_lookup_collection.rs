//! `EntrypointLookupCollection`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Asset/EntrypointLookupCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookupCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookupCollectionInterface"])
        .import(&[r"Psr\Container\ContainerInterface"])
        .property("private $buildEntrypoints")
        .property("private $defaultBuildName")
        .method(
            "__construct(ContainerInterface $buildEntrypoints, ?string $defaultBuildName = null)",
            constructor,
        )
        .method(
            "getEntrypointLookup(?string $buildName = null): EntrypointLookupInterface",
            get_entrypoint_lookup,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let build_entrypoints = &args[0];
    let default_build_name = &args[1];
    this.set("buildEntrypoints", build_entrypoints.clone())?;
    this.set("defaultBuildName", default_build_name.clone())?;
    Ok(Value::Null)
}

/// `getEntrypointLookup()`.
fn get_entrypoint_lookup(this: &Value, args: &[Value]) -> Outcome {
    let mut build_name = args[0].clone();
    if build_name.is_null() {
        if this.get("defaultBuildName")?.is_null() {
            return Err(php::exception(
                r"Symfony\WebpackEncoreBundle\Exception\UndefinedBuildException",
                &[&Value::from(
                    "There is no default build configured: please pass an argument to \
                 getEntrypointLookup().",
                )],
            )?);
        }
        build_name = this.get("defaultBuildName")?;
    }
    if !this
        .get("buildEntrypoints")?
        .call("has", &[&build_name])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\WebpackEncoreBundle\Exception\UndefinedBuildException",
            &[&php::sprintf(&[
                &Value::from("The build \"%s\" is not configured"),
                &build_name,
            ])?],
        )?);
    }
    this.get("buildEntrypoints")?.call("get", &[&build_name])
}
