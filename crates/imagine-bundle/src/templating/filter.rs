//! `FilterTrait`.
//!
//! Upstream: liip/imagine-bundle/Templating/FilterTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn filter(class: Class) -> Class {
    class
        .property("private $cache")
        .setter(
            r"__construct(\Liip\ImagineBundle\Imagine\Cache\CacheManager $cache)",
            "cache",
        )
        .method(
            "filter($path, $filter, array $config = [], $resolver = null, $referenceType = 0)",
            filter_method,
        )
        .method(
            "filterCache(\
                 string $path, string $filter, array $config = [], ?string $resolver = null): \
                 string",
            filter_cache,
        )
        .method("getName()", get_name)
}

/// `filter()`.
fn filter_method(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    let config = &args[2];
    let resolver = &args[3];
    let reference_type = &args[4];
    this.get("cache")?.call(
        "getBrowserPath",
        &[
            &php::parse_url(&[path, &Value::from(5)])?,
            filter,
            config,
            resolver,
            reference_type,
        ],
    )
}

/// `filterCache()`.
fn filter_cache(this: &Value, args: &[Value]) -> Outcome {
    let mut path = args[0].clone();
    let filter = &args[1];
    let config = &args[2];
    let resolver = &args[3];
    path = php::parse_url(&[&path, &Value::from(5)])?;
    if config.is_truthy() {
        path = this
            .get("cache")?
            .call("getRuntimePath", &[&path, config])?;
    }
    this.get("cache")?
        .call("resolve", &[&path, filter, resolver])
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("liip_imagine".into())
}
