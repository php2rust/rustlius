//! `Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/Promotion.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\Promotion";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ArchivableInterface",
        ])
        .uses(resource::model::archivable::archivable)
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[
            "DateTimeInterface",
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $name")
        .property("protected $description")
        .property("protected $priority = 0")
        .property("protected $exclusive = false")
        .property("protected $usageLimit")
        .property("protected $used = 0")
        .property("protected $startsAt")
        .property("protected $endsAt")
        .property("protected $couponBased = false")
        .property("protected $coupons")
        .property("protected $rules")
        .property("protected $actions")
        .property("protected bool $appliesToDiscounted = true")
        .property("protected bool $trackUsage = true")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .getter("getPriority(): int", "priority")
        .method("setPriority(?int $priority): void", set_priority)
        .getter("isExclusive(): bool", "exclusive")
        .setter("setExclusive(?bool $exclusive): void", "exclusive")
        .getter("getUsageLimit(): ?int", "usageLimit")
        .setter("setUsageLimit(?int $usageLimit): void", "usageLimit")
        .getter("getUsed(): int", "used")
        .setter("setUsed(?int $used): void", "used")
        .method("incrementUsed(): void", increment_used)
        .method("decrementUsed(): void", decrement_used)
        .getter("getStartsAt(): ?DateTimeInterface", "startsAt")
        .setter(
            "setStartsAt(?DateTimeInterface $startsAt): void",
            "startsAt",
        )
        .getter("getEndsAt(): ?DateTimeInterface", "endsAt")
        .setter("setEndsAt(?DateTimeInterface $endsAt): void", "endsAt")
        .getter("isCouponBased(): bool", "couponBased")
        .method("setCouponBased(?bool $couponBased): void", set_coupon_based)
        .getter("getCoupons(): Collection", "coupons")
        .not_empty("hasCoupons(): bool", "coupons")
        .contains(
            "hasCoupon(PromotionCouponInterface $coupon): bool",
            "coupons",
        )
        .method(
            "addCoupon(PromotionCouponInterface $coupon): void",
            add_coupon,
        )
        .method(
            "removeCoupon(PromotionCouponInterface $coupon): void",
            remove_coupon,
        )
        .getter("getRules(): Collection", "rules")
        .not_empty("hasRules(): bool", "rules")
        .contains("hasRule(PromotionRuleInterface $rule): bool", "rules")
        .method("addRule(PromotionRuleInterface $rule): void", add_rule)
        .method(
            "removeRule(PromotionRuleInterface $rule): void",
            remove_rule,
        )
        .getter("getActions(): Collection", "actions")
        .not_empty("hasActions(): bool", "actions")
        .contains(
            "hasAction(PromotionActionInterface $action): bool",
            "actions",
        )
        .method(
            "addAction(PromotionActionInterface $action): void",
            add_action,
        )
        .method(
            "removeAction(PromotionActionInterface $action): void",
            remove_action,
        )
        .getter("getAppliesToDiscounted(): bool", "appliesToDiscounted")
        .setter(
            "setAppliesToDiscounted(bool $applyOnDiscounted): void",
            "appliesToDiscounted",
        )
        .getter("isTrackUsage(): bool", "trackUsage")
        .setter("setTrackUsage(bool $trackUsage): void", "trackUsage")
        .method("getLabel(): ?string", get_label)
        .method("setLabel(?string $label): void", set_label)
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): PromotionTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("coupons", collection::empty())?;
    this.set("rules", collection::empty())?;
    this.set("actions", collection::empty())?;
    Ok(Value::Null)
}

/// `setPriority()`.
fn set_priority(this: &Value, args: &[Value]) -> Outcome {
    let priority = &args[0];
    this.set(
        "priority",
        match priority.clone() {
            Value::Null => Value::from(-1),
            value => value,
        },
    )?;
    Ok(Value::Null)
}

/// `incrementUsed()`.
fn increment_used(this: &Value, _: &[Value]) -> Outcome {
    this.set("used", ops::add(&this.get("used")?, &Value::from(1))?)?;
    Ok(Value::Null)
}

/// `decrementUsed()`.
fn decrement_used(this: &Value, _: &[Value]) -> Outcome {
    this.set("used", ops::sub(&this.get("used")?, &Value::from(1))?)?;
    Ok(Value::Null)
}

/// `setCouponBased()`.
fn set_coupon_based(this: &Value, args: &[Value]) -> Outcome {
    let coupon_based = &args[0];
    this.set("couponBased", Value::from(coupon_based.is_truthy()))?;
    Ok(Value::Null)
}

/// `addCoupon()`.
fn add_coupon(this: &Value, args: &[Value]) -> Outcome {
    let coupon = &args[0];
    if !this.call("hasCoupon", &[coupon])?.is_truthy() {
        coupon.call("setPromotion", &[this])?;
        this.get("coupons")?.call("add", &[coupon])?;
    }
    Ok(Value::Null)
}

/// `removeCoupon()`.
fn remove_coupon(this: &Value, args: &[Value]) -> Outcome {
    let coupon = &args[0];
    coupon.call("setPromotion", &[&Value::Null])?;
    this.get("coupons")?.call("removeElement", &[coupon])?;
    Ok(Value::Null)
}

/// `addRule()`.
fn add_rule(this: &Value, args: &[Value]) -> Outcome {
    let rule = &args[0];
    if !this.call("hasRule", &[rule])?.is_truthy() {
        rule.call("setPromotion", &[this])?;
        this.get("rules")?.call("add", &[rule])?;
    }
    Ok(Value::Null)
}

/// `removeRule()`.
fn remove_rule(this: &Value, args: &[Value]) -> Outcome {
    let rule = &args[0];
    rule.call("setPromotion", &[&Value::Null])?;
    this.get("rules")?.call("removeElement", &[rule])?;
    Ok(Value::Null)
}

/// `addAction()`.
fn add_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    if !this.call("hasAction", &[action])?.is_truthy() {
        action.call("setPromotion", &[this])?;
        this.get("actions")?.call("add", &[action])?;
    }
    Ok(Value::Null)
}

/// `removeAction()`.
fn remove_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    action.call("setPromotion", &[&Value::Null])?;
    this.get("actions")?.call("removeElement", &[action])?;
    Ok(Value::Null)
}

/// `getLabel()`.
fn get_label(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getLabel", &[])
}

/// `setLabel()`.
fn set_label(this: &Value, args: &[Value]) -> Outcome {
    let label = &args[0];
    this.call("getTranslation", &[])?
        .call("setLabel", &[label])?;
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
        r"Sylius\Component\Promotion\Model\PromotionTranslation",
        &[],
    )
}
