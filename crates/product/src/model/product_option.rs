//! `ProductOption`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductOption.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductOption";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Model\ProductOptionInterface",
            "Stringable",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $position")
        .property("protected $values")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .method("getName(): ?string", get_name)
        .method("setName(?string $name): void", set_name)
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .getter("getValues(): Collection", "values")
        .method(
            "addValue(ProductOptionValueInterface $optionValue): void",
            add_value,
        )
        .method(
            "removeValue(ProductOptionValueInterface $optionValue): void",
            remove_value,
        )
        .contains(
            "hasValue(ProductOptionValueInterface $optionValue): bool",
            "values",
        )
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): ProductOptionTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("values", collection::empty())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getName", &[])
}

/// `setName()`.
fn set_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("getTranslation", &[])?.call("setName", &[name])?;
    Ok(Value::Null)
}

/// `addValue()`.
fn add_value(this: &Value, args: &[Value]) -> Outcome {
    let option_value = &args[0];
    if !this.call("hasValue", &[option_value])?.is_truthy() {
        option_value.call("setOption", &[this])?;
        this.get("values")?.call("add", &[option_value])?;
    }
    Ok(Value::Null)
}

/// `removeValue()`.
fn remove_value(this: &Value, args: &[Value]) -> Outcome {
    let option_value = &args[0];
    if this.call("hasValue", &[option_value])?.is_truthy() {
        this.get("values")?.call("removeElement", &[option_value])?;
        option_value.call("setOption", &[&Value::Null])?;
    }
    Ok(Value::Null)
}

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let translation = this.call("doGetTranslation", &[locale])?;
    Ok(translation)
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Sylius\Component\Product\Model\ProductOptionTranslation",
        &[],
    )
}
