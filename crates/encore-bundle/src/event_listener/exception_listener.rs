//! `ExceptionListener`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/EventListener/ExceptionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\EventListener\ExceptionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookupCollection"])
        .property("private $entrypointLookupCollection")
        .property("private $buildNames")
        .method(
            "__construct(\
                 EntrypointLookupCollection $entrypointLookupCollection, array $buildNames)",
            constructor,
        )
        .method("onKernelException(): void", on_kernel_exception)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entrypoint_lookup_collection = &args[0];
    let build_names = &args[1];
    this.set(
        "entrypointLookupCollection",
        entrypoint_lookup_collection.clone(),
    )?;
    this.set("buildNames", build_names.clone())?;
    Ok(Value::Null)
}

/// `onKernelException()`.
fn on_kernel_exception(this: &Value, _: &[Value]) -> Outcome {
    for (_, build_name) in this.get("buildNames")?.pairs()? {
        this.get("entrypointLookupCollection")?
            .call("getEntrypointLookup", &[&build_name])?
            .call("reset", &[])?;
    }
    Ok(Value::Null)
}
