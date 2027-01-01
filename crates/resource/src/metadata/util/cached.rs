//! `CachedTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Util/CachedTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn cached(class: Class) -> Class {
    class
        .property(r"private \Psr\Cache\CacheItemPoolInterface $cacheItemPool")
        .property("private array $localCache = []")
        .method(
            "private getCached(string $cacheKey, callable $getValue): mixed",
            get_cached,
        )
}

/// `getCached()`.
fn get_cached(this: &Value, args: &[Value]) -> Outcome {
    let cache_key = &args[0];
    let get_value = &args[1];
    let mut cache_item = Value::Null;
    if php::array_key_exists(&[cache_key, &this.get("localCache")?])?.is_truthy() {
        return this.get("localCache")?.item(cache_key);
    }
    match php::attempt(|| {
        cache_item = this.get("cacheItemPool")?.call("getItem", &[cache_key])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &[r"Psr\Cache\CacheException"]) => {
            return Ok({
                this.assign_item(
                    "localCache",
                    &[Some(cache_key.clone())],
                    get_value.run(&[])?,
                )?;
                this.get("localCache")?.item(cache_key)?
            });
        }
        Err(thrown) => return Err(thrown),
    }
    if cache_item.call("isHit", &[])?.is_truthy() {
        return Ok({
            this.assign_item(
                "localCache",
                &[Some(cache_key.clone())],
                cache_item.call("get", &[])?,
            )?;
            this.get("localCache")?.item(cache_key)?
        });
    }
    let value = get_value.run(&[])?;
    cache_item.call("set", &[&value])?;
    this.get("cacheItemPool")?.call("save", &[&cache_item])?;
    Ok({
        this.assign_item("localCache", &[Some(cache_key.clone())], value.clone())?;
        this.get("localCache")?.item(cache_key)?
    })
}
