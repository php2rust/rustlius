//! `TaxCategory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Model/TaxCategory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxation\Model\TaxCategory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Taxation\Model\TaxCategoryInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $name")
        .property("protected $description")
        .property("protected $rates")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .getter("getRates(): Collection", "rates")
        .method("addRate(TaxRateInterface $rate): void", add_rate)
        .method("removeRate(TaxRateInterface $rate): void", remove_rate)
        .contains("hasRate(TaxRateInterface $rate): bool", "rates")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("rates", collection::empty())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}

/// `addRate()`.
fn add_rate(this: &Value, args: &[Value]) -> Outcome {
    let rate = &args[0];
    if !this.call("hasRate", &[rate])?.is_truthy() {
        rate.call("setCategory", &[this])?;
        this.get("rates")?.call("add", &[rate])?;
    }
    Ok(Value::Null)
}

/// `removeRate()`.
fn remove_rate(this: &Value, args: &[Value]) -> Outcome {
    let rate = &args[0];
    if this.call("hasRate", &[rate])?.is_truthy() {
        rate.call("setCategory", &[&Value::Null])?;
        this.get("rates")?.call("removeElement", &[rate])?;
    }
    Ok(Value::Null)
}
