//! `Currency`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Currency/Model/Currency.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Currency\Model\Currency";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Currency\Model\CurrencyInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .property("protected $id")
        .property("protected $code")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .method("getName(): ?string", get_name)
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getCode", &[])?)
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    let code = this.call("getCode", &[])?;
    if code.is_null() {
        return Ok(Value::Null);
    }
    intl::currency(&[&code])
}
