//! `TaxRate`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Model/TaxRate.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxation\Model\TaxRate";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Taxation\Model\TaxRateInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&["DateTimeInterface"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $category")
        .property("protected $name")
        .property("protected $amount = 0.0")
        .property("protected $includedInPrice = false")
        .property("protected $calculator")
        .property("protected ?DateTimeInterface $startDate = null")
        .property("protected ?DateTimeInterface $endDate = null")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getCategory(): ?TaxCategoryInterface", "category")
        .setter(
            "setCategory(?TaxCategoryInterface $category): void",
            "category",
        )
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .method("getAmount(): float", get_amount)
        .method("getAmountAsPercentage(): float", get_amount_as_percentage)
        .setter("setAmount(?float $amount): void", "amount")
        .getter("isIncludedInPrice(): bool", "includedInPrice")
        .setter(
            "setIncludedInPrice(?bool $includedInPrice): void",
            "includedInPrice",
        )
        .getter("getCalculator(): ?string", "calculator")
        .setter("setCalculator(?string $calculator): void", "calculator")
        .method("getLabel(): ?string", get_label)
        .getter("getStartDate(): ?DateTimeInterface", "startDate")
        .setter(
            "setStartDate(?DateTimeInterface $startDate): void",
            "startDate",
        )
        .getter("getEndDate(): ?DateTimeInterface", "endDate")
        .setter("setEndDate(?DateTimeInterface $endDate): void", "endDate")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `getAmount()`.
fn get_amount(this: &Value, _: &[Value]) -> Outcome {
    Ok(php::floatval(&this.get("amount")?))
}

/// `getAmountAsPercentage()`.
fn get_amount_as_percentage(this: &Value, _: &[Value]) -> Outcome {
    ops::mul(&this.get("amount")?, &Value::from(100))
}

/// `getLabel()`.
fn get_label(this: &Value, _: &[Value]) -> Outcome {
    php::sprintf(&[
        &Value::from("%s (%s%%)"),
        &this.get("name")?,
        &this.call("getAmountAsPercentage", &[])?,
    ])
}
