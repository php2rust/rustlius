//! `PromotionProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Processor/PromotionProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Processor\PromotionProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Processor\PromotionProcessorInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Action\PromotionApplicatorInterface",
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Component\Promotion\Provider\PreQualifiedPromotionsProviderInterface",
        ])
        .property("private PreQualifiedPromotionsProviderInterface $preQualifiedPromotionsProvider")
        .property("private PromotionEligibilityCheckerInterface $promotionEligibilityChecker")
        .property("private PromotionApplicatorInterface $promotionApplicator")
        .method(
            "__construct(\
                 PreQualifiedPromotionsProviderInterface $preQualifiedPromotionsProvider, \
                 PromotionEligibilityCheckerInterface $promotionEligibilityChecker, \
                 PromotionApplicatorInterface $promotionApplicator)",
            constructor,
        )
        .method("process(PromotionSubjectInterface $subject): void", process)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("preQualifiedPromotionsProvider", args[0].clone())?;
    this.set("promotionEligibilityChecker", args[1].clone())?;
    this.set("promotionApplicator", args[2].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    for (_, promotion) in subject.call("getPromotions", &[])?.pairs()? {
        this.get("promotionApplicator")?
            .call("revert", &[subject, &promotion])?;
    }
    let pre_qualified_promotions = this
        .get("preQualifiedPromotionsProvider")?
        .call("getPromotions", &[subject])?;
    for (_, promotion) in pre_qualified_promotions.pairs()? {
        if promotion.call("isExclusive", &[])?.is_truthy()
            && this
                .get("promotionEligibilityChecker")?
                .call("isEligible", &[subject, &promotion])?
                .is_truthy()
        {
            this.get("promotionApplicator")?
                .call("apply", &[subject, &promotion])?;
            return Ok(Value::Null);
        }
    }
    for (_, promotion) in pre_qualified_promotions.pairs()? {
        if !promotion.call("isExclusive", &[])?.is_truthy()
            && this
                .get("promotionEligibilityChecker")?
                .call("isEligible", &[subject, &promotion])?
                .is_truthy()
        {
            this.get("promotionApplicator")?
                .call("apply", &[subject, &promotion])?;
        }
    }
    Ok(Value::Null)
}
