//! `CachedResourceClassListFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/CachedResourceClassListFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Resource\Factory\CachedResourceClassListFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceClassListFactoryInterface",
        ])
        .uses(crate::metadata::util::cached::cached)
        .import(&[
            r"Psr\Cache\CacheItemPoolInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceClassList",
        ])
        .property("private readonly ResourceClassListFactoryInterface $decorated")
        .method(
            "__construct(\
                 CacheItemPoolInterface $cacheItemPool, ResourceClassListFactoryInterface \
                 $decorated)",
            constructor,
        )
        .method("create(): ResourceClassList", create)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[1].clone())?;
    let cache_item_pool = &args[0];
    this.set("cacheItemPool", cache_item_pool.clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "getCached",
        &[&Value::from("resource_class_list"), &{
            let this = this.clone();
            php::closure(move |_| {
                let this = &this;
                this.get("decorated")?.call("create", &[])
            })
        }],
    )
}
