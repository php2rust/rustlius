//! `GeneratePromotionCoupon`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Promotion/GeneratePromotionCoupon.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Promotion\GeneratePromotionCoupon";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Promotion\Generator\ReadablePromotionCouponGeneratorInstructionInterface"])
.import(&["DateTimeInterface"])
.property("protected readonly string $promotionCode")
.property("protected readonly ?string $prefix")
.property("protected readonly ?int $codeLength")
.property("protected readonly ?string $suffix")
.property("protected readonly ?int $amount")
.property("protected readonly ?DateTimeInterface $expiresAt")
.property("protected readonly ?int $usageLimit")
.property("protected readonly bool $trackUsage")
.method("__construct(\
                 string $promotionCode, ?string $prefix = null, ?int $codeLength = null, \
                 ?string $suffix = null, ?int $amount = null, ?DateTimeInterface $expiresAt = \
                 null, ?int $usageLimit = null, bool $trackUsage = true)", constructor)
.getter("getPromotionCode(): string", "promotionCode")
.getter("getAmount(): int", "amount")
.getter("getCodeLength(): int", "codeLength")
.getter("getPrefix(): ?string", "prefix")
.getter("getSuffix(): ?string", "suffix")
.getter("getExpiresAt(): ?DateTimeInterface", "expiresAt")
.getter("getUsageLimit(): ?int", "usageLimit")
.getter("isTrackUsage(): bool", "trackUsage")
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionCode", args[0].clone())?;
    this.set("prefix", args[1].clone())?;
    this.set("codeLength", args[2].clone())?;
    this.set("suffix", args[3].clone())?;
    this.set("amount", args[4].clone())?;
    this.set("expiresAt", args[5].clone())?;
    this.set("usageLimit", args[6].clone())?;
    this.set("trackUsage", args[7].clone())?;
    Ok(Value::Null)
}
