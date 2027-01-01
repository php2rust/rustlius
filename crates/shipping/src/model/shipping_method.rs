//! `ShippingMethod`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Model/ShippingMethod.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Model\ShippingMethod";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Shipping\Model\ShippingMethodInterface",
            "Stringable",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ArchivableInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::archivable::archivable)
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
        .property("protected $position")
        .property("protected $category")
        .property("protected $categoryRequirement = 1")
        .property("protected $calculator")
        .property("protected $configuration = []")
        .property("protected $rules")
        .property("protected $minDeliveryTimeDays")
        .property("protected $maxDeliveryTimeDays")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .getter("getCategory(): ?ShippingCategoryInterface", "category")
        .setter(
            "setCategory(?ShippingCategoryInterface $category): void",
            "category",
        )
        .getter("getCategoryRequirement(): ?int", "categoryRequirement")
        .setter(
            "setCategoryRequirement(?int $categoryRequirement): void",
            "categoryRequirement",
        )
        .method("getName(): ?string", get_name)
        .method("setName(?string $name): void", set_name)
        .method("getDescription(): ?string", get_description)
        .method(
            "setDescription(?string $description): void",
            set_description,
        )
        .getter("getCalculator(): ?string", "calculator")
        .setter("setCalculator(?string $calculator): void", "calculator")
        .getter("getConfiguration(): array", "configuration")
        .setter(
            "setConfiguration(array $configuration): void",
            "configuration",
        )
        .getter("getRules(): Collection", "rules")
        .not_empty("hasRules(): bool", "rules")
        .contains("hasRule(ShippingMethodRuleInterface $rule): bool", "rules")
        .method("addRule(ShippingMethodRuleInterface $rule): void", add_rule)
        .method(
            "removeRule(ShippingMethodRuleInterface $rule): void",
            remove_rule,
        )
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .getter("getMinDeliveryTimeDays(): ?int", "minDeliveryTimeDays")
        .setter(
            "setMinDeliveryTimeDays(?int $days): void",
            "minDeliveryTimeDays",
        )
        .getter("getMaxDeliveryTimeDays(): ?int", "maxDeliveryTimeDays")
        .setter(
            "setMaxDeliveryTimeDays(?int $days): void",
            "maxDeliveryTimeDays",
        )
        .method(
            "protected createTranslation(): ShippingMethodTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("rules", collection::empty())?;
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

/// `getDescription()`.
fn get_description(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getDescription", &[])
}

/// `setDescription()`.
fn set_description(this: &Value, args: &[Value]) -> Outcome {
    let description = &args[0];
    this.call("getTranslation", &[])?
        .call("setDescription", &[description])?;
    Ok(Value::Null)
}

/// `addRule()`.
fn add_rule(this: &Value, args: &[Value]) -> Outcome {
    let rule = &args[0];
    if !this.call("hasRule", &[rule])?.is_truthy() {
        rule.call("setShippingMethod", &[this])?;
        this.get("rules")?.call("add", &[rule])?;
    }
    Ok(Value::Null)
}

/// `removeRule()`.
fn remove_rule(this: &Value, args: &[Value]) -> Outcome {
    let rule = &args[0];
    rule.call("setShippingMethod", &[&Value::Null])?;
    this.get("rules")?.call("removeElement", &[rule])?;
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
        r"Sylius\Component\Shipping\Model\ShippingMethodTranslation",
        &[],
    )
}
