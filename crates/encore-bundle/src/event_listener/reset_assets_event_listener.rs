//! `ResetAssetsEventListener`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/EventListener/ResetAssetsEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\EventListener\ResetAssetsEventListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Symfony\Component\HttpKernel\Event\FinishRequestEvent",
            r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookupCollection",
        ])
        .property("private $entrypointLookupCollection")
        .property("private $buildNames")
        .method(
            "__construct(\
                 EntrypointLookupCollection $entrypointLookupCollection, array $buildNames)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("resetAssets(FinishRequestEvent $event): void", reset_assets)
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

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.finish_request" => "resetAssets"],
    ))
}

/// `resetAssets()`.
fn reset_assets(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, name) in this.get("buildNames")?.pairs()? {
        this.get("entrypointLookupCollection")?
            .call("getEntrypointLookup", &[&name])?
            .call("reset", &[])?;
    }
    Ok(Value::Null)
}
