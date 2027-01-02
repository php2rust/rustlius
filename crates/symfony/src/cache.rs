//! The cache warmer that an application's own class extends.
//!
//! Upstream: symfony/cache CacheWarmer/AbstractPhpFileCacheWarmer.php

use php_class::prelude::*;
use symfony_cache::array_adapter::ArrayAdapterObject;
use symfony_cache::cache_warmer::abstract_php_file_cache_warmer::{
    ABSTRACT_PHP_FILE_CACHE_WARMER, warm_up,
};

pub(crate) fn declare() {
    Class::new(ABSTRACT_PHP_FILE_CACHE_WARMER)
        .abstract_class()
        .implements(&[r"Symfony\Component\HttpKernel\CacheWarmer\CacheWarmerInterface"])
        .property("private string $phpArrayFile")
        .method("__construct(string $phpArrayFile)", |this, args| {
            this.set("phpArrayFile", args[0].clone())?;
            Ok(Value::Null)
        })
        .method("isOptional(): bool", |_, _| Ok(true.into()))
        .method(
            "warmUp(string $cacheDir, ?string $buildDir = null): array",
            run,
        )
        .register();
}

/// `warmUp()`: `doWarmUp()` of the subclass fills an `ArrayAdapter`, whose
/// values go to the file.
fn run(this: &Value, args: &[Value]) -> Outcome {
    let file = this.get("phpArrayFile")?.text()?;
    let classes = warm_up(&file, |adapter| {
        let adapter = Value::new_object(ArrayAdapterObject(adapter.clone()));
        let arguments = [&args[0], &adapter, &args[1]];
        Ok(this.call("doWarmUp", &arguments)?.is_truthy())
    })?;
    Ok(PhpArray::list(classes.into_iter().map(Value::from)).into())
}
