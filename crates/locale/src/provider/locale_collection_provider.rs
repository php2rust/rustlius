//! `LocaleCollectionProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Provider/LocaleCollectionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Provider\LocaleCollectionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Provider\LocaleCollectionProviderInterface"])
        .import(&[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
        .property("private RepositoryInterface $localeRepository")
        .method(
            "__construct(RepositoryInterface $localeRepository)",
            constructor,
        )
        .method("getAll(): array", get_all)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getAll()`.
fn get_all(this: &Value, _: &[Value]) -> Outcome {
    let mut locales = Value::from(PhpArray::new());
    for (_, locale) in this
        .get("localeRepository")?
        .call("findAll", &[])?
        .pairs()?
    {
        php::assign(&mut locales, &[Some(locale.call("getCode", &[])?)], locale)?;
    }
    Ok(locales)
}
