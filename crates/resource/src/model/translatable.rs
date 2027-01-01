//! `TranslatableTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Model/TranslatableTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn translatable(class: Class) -> Class {
    class
        .property("protected $translations")
        .property("protected $translationsCache = []")
        .property("protected $currentLocale")
        .property("protected $currentTranslation")
        .property("protected $fallbackLocale")
        .method("__construct()", constructor)
        .method(
            r"getTranslation(?string $locale = null): \Sylius\Resource\Model\TranslationInterface",
            get_translation,
        )
        .getter(
            r"getTranslations(): \Doctrine\Common\Collections\Collection",
            "translations",
        )
        .method(
            r"hasTranslation(\Sylius\Resource\Model\TranslationInterface $translation): bool",
            has_translation,
        )
        .method(
            r"addTranslation(\Sylius\Resource\Model\TranslationInterface $translation): void",
            add_translation,
        )
        .method(
            r"removeTranslation(\Sylius\Resource\Model\TranslationInterface $translation): void",
            remove_translation,
        )
        .setter(
            "setCurrentLocale(string $currentLocale): void",
            "currentLocale",
        )
        .setter(
            "setFallbackLocale(string $fallbackLocale): void",
            "fallbackLocale",
        )
        .method(
            r"protected createTranslation(): \Sylius\Resource\Model\TranslationInterface",
            |_, _| {
                Err(php::abstract_method(
                    r"Sylius\Resource\Model\TranslatableTrait",
                    "createTranslation",
                ))
            },
        )
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("translations", collection::empty())?;
    Ok(Value::Null)
}

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let mut locale = args[0].clone();
    locale = match locale.clone() {
        value if value.is_truthy() => value,
        _ => this.get("currentLocale")?,
    };
    if locale.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&Value::from(
                "No locale has been set and current locale is undefined.",
            )],
        )?);
    }
    if this.get("translationsCache")?.has_item(&locale)? {
        return this.get("translationsCache")?.item(&locale);
    }
    let mut translation = this.get("translations")?.call("get", &[&locale])?;
    if !translation.is_null() {
        this.assign_item("translationsCache", &[Some(locale)], translation.clone())?;
        return Ok(translation);
    }
    if !same(&locale, &this.get("fallbackLocale")?) {
        if this
            .get("translationsCache")?
            .has_item(&this.get("fallbackLocale")?)?
        {
            return this
                .get("translationsCache")?
                .item(&this.get("fallbackLocale")?);
        }
        let fallback_translation = this
            .get("translations")?
            .call("get", &[&this.get("fallbackLocale")?])?;
        if !fallback_translation.is_null() {
            this.assign_item(
                "translationsCache",
                &[Some(this.get("fallbackLocale")?)],
                fallback_translation.clone(),
            )?;
            return Ok(fallback_translation);
        }
    }
    translation = this.call("createTranslation", &[])?;
    translation.call("setLocale", &[&locale])?;
    this.call("addTranslation", &[&translation])?;
    this.assign_item("translationsCache", &[Some(locale)], translation.clone())?;
    Ok(translation)
}

/// `hasTranslation()`.
fn has_translation(this: &Value, args: &[Value]) -> Outcome {
    let translation = &args[0];
    Ok(Value::from(
        this.get("translationsCache")?
            .has_item(&translation.call("getLocale", &[])?)?
            || this
                .get("translations")?
                .call("containsKey", &[&translation.call("getLocale", &[])?])?
                .is_truthy(),
    ))
}

/// `addTranslation()`.
fn add_translation(this: &Value, args: &[Value]) -> Outcome {
    let translation = &args[0];
    if !this.call("hasTranslation", &[translation])?.is_truthy() {
        this.assign_item(
            "translationsCache",
            &[Some(translation.call("getLocale", &[])?)],
            translation.clone(),
        )?;
        this.get("translations")?
            .call("set", &[&translation.call("getLocale", &[])?, translation])?;
        translation.call("setTranslatable", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeTranslation()`.
fn remove_translation(this: &Value, args: &[Value]) -> Outcome {
    let translation = &args[0];
    if this
        .get("translations")?
        .call("removeElement", &[translation])?
        .is_truthy()
    {
        this.unset_item("translationsCache", &translation.call("getLocale", &[])?)?;
        translation.call("setTranslatable", &[&Value::Null])?;
    }
    Ok(Value::Null)
}
