//! `LocaleModificationListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Doctrine/EventListener/LocaleModificationListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\LocaleBundle\Doctrine\EventListener\LocaleModificationListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Symfony\Contracts\Cache\CacheInterface"])
        .property("private CacheInterface $cache")
        .method("__construct(CacheInterface $cache)", constructor)
        .method("invalidateCachedLocales(): void", invalidate_cached_locales)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cache", args[0].clone())?;
    Ok(Value::Null)
}

/// `invalidateCachedLocales()`.
fn invalidate_cached_locales(this: &Value, _: &[Value]) -> Outcome {
    this.get("cache")?
        .call("delete", &[&Value::from("sylius_locales")])?;
    Ok(Value::Null)
}
