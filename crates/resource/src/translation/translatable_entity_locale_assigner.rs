//! `TranslatableEntityLocaleAssigner`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Translation/TranslatableEntityLocaleAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Translation\TranslatableEntityLocaleAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Translation\TranslatableEntityLocaleAssignerInterface"])
        .import(&[
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
        ])
        .property("private TranslationLocaleProviderInterface $translationLocaleProvider")
        .method(
            "__construct(TranslationLocaleProviderInterface $translationLocaleProvider)",
            constructor,
        )
        .method(
            "assignLocale(TranslatableInterface $translatableEntity): void",
            assign_locale,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("translationLocaleProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `assignLocale()`.
fn assign_locale(this: &Value, args: &[Value]) -> Outcome {
    let translatable_entity = &args[0];
    let locale_code = this
        .get("translationLocaleProvider")?
        .call("getDefaultLocaleCode", &[])?;
    translatable_entity.call("setCurrentLocale", &[&locale_code])?;
    translatable_entity.call("setFallbackLocale", &[&locale_code])?;
    Ok(Value::Null)
}
