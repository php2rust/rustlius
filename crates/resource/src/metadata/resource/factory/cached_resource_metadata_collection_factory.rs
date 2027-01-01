//! `CachedResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/CachedResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\CachedResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Psr\Cache\CacheItemPoolInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private array $localCache = []")
        .property("private CacheItemPoolInterface $cacheItemPool")
        .property("private ResourceMetadataCollectionFactoryInterface $decorated")
        .method(
            "__construct(\
                 CacheItemPoolInterface $cacheItemPool, \
                 ResourceMetadataCollectionFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cacheItemPool", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut cache_item = Value::Null;
    let resource_metadata_collection;
    let cache_key = php::concat(&[
        &Value::from("sylius_resource_metadata_collection_"),
        &php::md5(&[resource_class])?,
    ])?;
    if php::array_key_exists(&[&cache_key, &this.get("localCache")?])?.is_truthy() {
        return construct(
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
            &[&this.get("localCache")?.item(&cache_key)?],
        );
    }
    match php::attempt(|| {
        cache_item = this.get("cacheItemPool")?.call("getItem", &[&cache_key])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &[r"Psr\Cache\CacheException"]) => {
            resource_metadata_collection =
                this.get("decorated")?.call("create", &[resource_class])?;
            this.assign_item(
                "localCache",
                &[Some(cache_key.clone())],
                php::to_array(&resource_metadata_collection)?,
            )?;
            return Ok(resource_metadata_collection);
        }
        Err(thrown) => return Err(thrown),
    }
    if cache_item.call("isHit", &[])?.is_truthy() {
        this.assign_item(
            "localCache",
            &[Some(cache_key.clone())],
            cache_item.call("get", &[])?,
        )?;
        return construct(
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
            &[&this.get("localCache")?.item(&cache_key)?],
        );
    }
    resource_metadata_collection = this.get("decorated")?.call("create", &[resource_class])?;
    this.assign_item(
        "localCache",
        &[Some(cache_key.clone())],
        php::to_array(&resource_metadata_collection)?,
    )?;
    cache_item.call("set", &[&this.get("localCache")?.item(&cache_key)?])?;
    this.get("cacheItemPool")?.call("save", &[&cache_item])?;
    Ok(resource_metadata_collection)
}
