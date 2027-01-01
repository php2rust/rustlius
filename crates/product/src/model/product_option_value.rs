//! `ProductOptionValue`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductOptionValue.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductOptionValue";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Model\ProductOptionValueInterface",
            "Stringable",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[r"Sylius\Resource\Model\TranslationInterface"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $option")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getOption(): ?ProductOptionInterface", "option")
        .setter("setOption(?ProductOptionInterface $option): void", "option")
        .method("getValue(): ?string", get_value)
        .method("setValue(?string $value): void", set_value)
        .method("getOptionCode(): ?string", get_option_code)
        .method("getName(): ?string", get_name)
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): ProductOptionValueTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationCollection", &[])?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getValue", &[])?)
}

/// `getValue()`.
fn get_value(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getValue", &[])
}

/// `setValue()`.
fn set_value(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.call("getTranslation", &[])?
        .call("setValue", &[value])?;
    Ok(Value::Null)
}

/// `getOptionCode()`.
fn get_option_code(this: &Value, _: &[Value]) -> Outcome {
    if this.get("option")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The option have not been created yet so you cannot access proxy methods.",
            )],
        )?);
    }
    this.get("option")?.call("getCode", &[])
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    if this.get("option")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The option have not been created yet so you cannot access proxy methods.",
            )],
        )?);
    }
    this.get("option")?.call("getName", &[])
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
        r"Sylius\Component\Product\Model\ProductOptionValueTranslation",
        &[],
    )
}
