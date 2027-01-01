//! `AbstractTranslation`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Model/AbstractTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Model\AbstractTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Model\TranslationInterface"])
        .property("protected ?string $locale = null")
        .property("protected ?TranslatableInterface $translatable = null")
        .method("getTranslatable(): TranslatableInterface", get_translatable)
        .method(
            "setTranslatable(?TranslatableInterface $translatable): void",
            set_translatable,
        )
        .getter("getLocale(): ?string", "locale")
        .setter("setLocale(?string $locale): void", "locale")
        .register();
}

/// `getTranslatable()`.
fn get_translatable(this: &Value, _: &[Value]) -> Outcome {
    let translatable = this.get("translatable")?;
    assert::not_null(&[&translatable])?;
    Ok(translatable)
}

/// `setTranslatable()`.
fn set_translatable(this: &Value, args: &[Value]) -> Outcome {
    let translatable = &args[0];
    if same(translatable, &this.get("translatable")?) {
        return Ok(Value::Null);
    }
    let previous_translatable = this.get("translatable")?;
    this.set("translatable", translatable.clone())?;
    if !previous_translatable.is_null() {
        previous_translatable.call("removeTranslation", &[this])?;
    }
    if !translatable.is_null() {
        translatable.call("addTranslation", &[this])?;
    }
    Ok(Value::Null)
}
