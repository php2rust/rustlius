//! `PromotionCoupon`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/PromotionCoupon.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\PromotionCoupon";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Model\PromotionCouponInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&["DateTimeImmutable", "DateTimeInterface"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $usageLimit")
        .property("protected $used = 0")
        .property("protected ?PromotionInterface $promotion = null")
        .property("protected bool $trackUsage = true")
        .property("protected ?DateTimeImmutable $trackUsageSince = null")
        .property("protected $expiresAt")
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getUsageLimit(): ?int", "usageLimit")
        .setter("setUsageLimit(?int $usageLimit): void", "usageLimit")
        .getter("getUsed(): int", "used")
        .setter("setUsed(int $used): void", "used")
        .method("incrementUsed(): void", increment_used)
        .method("decrementUsed(): void", decrement_used)
        .getter("getPromotion(): ?PromotionInterface", "promotion")
        .setter(
            "setPromotion(?PromotionInterface $promotion): void",
            "promotion",
        )
        .getter("getExpiresAt(): ?DateTimeInterface", "expiresAt")
        .setter(
            "setExpiresAt(?DateTimeInterface $expiresAt = null): void",
            "expiresAt",
        )
        .getter("isTrackUsage(): bool", "trackUsage")
        .method("setTrackUsage(bool $trackUsage): void", set_track_usage)
        .getter(
            "getTrackUsageSince(): ?DateTimeImmutable",
            "trackUsageSince",
        )
        .method("isValid(): bool", is_valid)
        .register();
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

/// `setTrackUsage()`.
fn set_track_usage(this: &Value, args: &[Value]) -> Outcome {
    let track_usage = &args[0];
    if track_usage.is_truthy() {
        this.set("trackUsageSince", construct("DateTimeImmutable", &[])?)?;
    } else {
        this.set("trackUsageSince", Value::Null)?;
    }
    this.set("trackUsage", track_usage.clone())?;
    Ok(Value::Null)
}

/// `isValid()`.
fn is_valid(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("usageLimit")?.is_null()
        && !ops::less(&this.get("used")?, &this.get("usageLimit")?)
    {
        return Ok(Value::from(false));
    }
    if !this.get("expiresAt")?.is_null()
        && ops::less(&this.get("expiresAt")?, &construct("DateTime", &[])?)
    {
        return Ok(Value::from(false));
    }
    Ok(Value::from(true))
}
