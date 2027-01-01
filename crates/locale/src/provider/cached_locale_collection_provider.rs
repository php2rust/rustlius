//! `CachedLocaleCollectionProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Provider/CachedLocaleCollectionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Provider\CachedLocaleCollectionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Provider\LocaleCollectionProviderInterface"])
        .import(&[r"Symfony\Contracts\Cache\CacheInterface"])
        .property("private LocaleCollectionProviderInterface $decorated")
        .property("private CacheInterface $cache")
        .method(
            "__construct(LocaleCollectionProviderInterface $decorated, CacheInterface $cache)",
            constructor,
        )
        .method("getAll(): array", get_all)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    this.set("cache", args[1].clone())?;
    Ok(Value::Null)
}

/// `getAll()`.
fn get_all(this: &Value, _: &[Value]) -> Outcome {
    this.get("cache")?.call(
        "get",
        &[&Value::from("sylius_locales"), &{
            let this = this.clone();
            php::closure(move |_| {
                let this = &this;
                this.get("decorated")?.call("getAll", &[])
            })
        }],
    )
}
