//! `EntrypointCacheWarmer`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/CacheWarmer/EntrypointCacheWarmer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\CacheWarmer\EntrypointCacheWarmer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\WebpackEncoreBundle\CacheWarmer\BaseCacheWarmer")
        .import(&[
            r"Symfony\Component\Cache\Adapter\ArrayAdapter",
            r"Symfony\Contracts\HttpClient\HttpClientInterface",
        ])
        .property("private $cacheKeys")
        .property("private $httpClient")
        .method(
            "__construct(\
                 array $cacheKeys, ?HttpClientInterface $httpClient, string $phpArrayFile)",
            constructor,
        )
        .method(
            "protected doWarmUp(\
                 string $cacheDir, ArrayAdapter $arrayAdapter, ?string $buildDir = null): bool",
            do_warm_up,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let cache_keys = &args[0];
    let http_client = &args[1];
    let php_array_file = &args[2];
    this.set("cacheKeys", cache_keys.clone())?;
    this.set("httpClient", http_client.clone())?;
    this.call_of(
        r"Symfony\WebpackEncoreBundle\CacheWarmer\BaseCacheWarmer",
        "__construct",
        &[php_array_file],
    )?;
    Ok(Value::Null)
}

/// `doWarmUp()`.
fn do_warm_up(this: &Value, args: &[Value]) -> Outcome {
    let array_adapter = &args[1];
    for (cache_key, path) in this.get("cacheKeys")?.pairs()? {
        if !php::str_starts_with(&[&path, &Value::from("http")])?.is_truthy()
            && !php::file_exists(&[&path])?.is_truthy()
        {
            continue;
        }
        let entry_point_lookup = construct(
            r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookup",
            &[
                &path,
                array_adapter,
                &cache_key,
                &Value::from(true),
                &this.get("httpClient")?,
            ],
        )?;
        match php::attempt(|| {
            entry_point_lookup.call("getJavaScriptFiles", &[&Value::from("dummy")])?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Symfony\WebpackEncoreBundle\Exception\EntrypointNotFoundException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Ok(Value::from(true))
}
