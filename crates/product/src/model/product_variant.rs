//! `ProductVariant`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductVariant.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductVariant";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Model\ProductVariantInterface",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::toggleable::toggleable)
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $product")
        .property("protected $optionValues")
        .property("protected $position")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .method("getName(): ?string", get_name)
        .method("setName(?string $name): void", set_name)
        .method("getDescriptor(): string", get_descriptor)
        .getter("getOptionValues(): Collection", "optionValues")
        .method(
            "addOptionValue(ProductOptionValueInterface $optionValue): void",
            add_option_value,
        )
        .method(
            "removeOptionValue(ProductOptionValueInterface $optionValue): void",
            remove_option_value,
        )
        .contains(
            "hasOptionValue(ProductOptionValueInterface $optionValue): bool",
            "optionValues",
        )
        .getter("getProduct(): ?ProductInterface", "product")
        .setter("setProduct(?ProductInterface $product): void", "product")
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): ProductVariantTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("optionValues", collection::empty())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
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

/// `getDescriptor()`.
fn get_descriptor(this: &Value, _: &[Value]) -> Outcome {
    let name = if this.call("getName", &[])?.is_truthy() {
        this.call("getName", &[])?
    } else {
        this.call("getProduct", &[])?.call("getName", &[])?
    };
    php::trim(&[&php::sprintf(&[
        &Value::from("%s (%s)"),
        &name,
        &this.get("code")?,
    ])?])
}

/// `addOptionValue()`.
fn add_option_value(this: &Value, args: &[Value]) -> Outcome {
    let option_value = &args[0];
    if !this.call("hasOptionValue", &[option_value])?.is_truthy() {
        this.get("optionValues")?.call("add", &[option_value])?;
    }
    Ok(Value::Null)
}

/// `removeOptionValue()`.
fn remove_option_value(this: &Value, args: &[Value]) -> Outcome {
    let option_value = &args[0];
    if this.call("hasOptionValue", &[option_value])?.is_truthy() {
        this.get("optionValues")?
            .call("removeElement", &[option_value])?;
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
        r"Sylius\Component\Product\Model\ProductVariantTranslation",
        &[],
    )
}
