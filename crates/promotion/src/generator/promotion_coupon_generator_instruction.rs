//! `PromotionCouponGeneratorInstruction`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Generator/PromotionCouponGeneratorInstruction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Generator\PromotionCouponGeneratorInstruction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Promotion\Generator\ReadablePromotionCouponGeneratorInstructionInterface"])
.import(&["DateTimeInterface"])
.property("private ?int $amount")
.property("private ?string $prefix")
.property("private ?int $codeLength")
.property("private ?string $suffix")
.property("private ?DateTimeInterface $expiresAt")
.property("private ?int $usageLimit")
.property("private bool $trackUsage")
.method("__construct(\
                 ?int $amount = 5, ?string $prefix = null, ?int $codeLength = 6, ?string \
                 $suffix = null, ?DateTimeInterface $expiresAt = null, ?int $usageLimit = null, \
                 bool $trackUsage = true)", constructor)
.getter("getAmount(): ?int", "amount")
.getter("getPrefix(): ?string", "prefix")
.getter("getCodeLength(): ?int", "codeLength")
.getter("getSuffix(): ?string", "suffix")
.getter("getExpiresAt(): ?DateTimeInterface", "expiresAt")
.getter("getUsageLimit(): ?int", "usageLimit")
.getter("isTrackUsage(): bool", "trackUsage")
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("amount", args[0].clone())?;
    this.set("prefix", args[1].clone())?;
    this.set("codeLength", args[2].clone())?;
    this.set("suffix", args[3].clone())?;
    this.set("expiresAt", args[4].clone())?;
    this.set("usageLimit", args[5].clone())?;
    this.set("trackUsage", args[6].clone())?;
    Ok(Value::Null)
}
