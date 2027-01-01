//! `WithoutOwnAdjustmentsPromotionEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/WithoutOwnAdjustmentsPromotionEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Checker\Eligibility\WithoutOwnAdjustmentsPromotionEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Action\PromotionApplicatorInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private PromotionEligibilityCheckerInterface $promotionEligibilityChecker")
        .property("private PromotionApplicatorInterface $promotionApplicator")
        .method(
            "__construct(\
                 PromotionEligibilityCheckerInterface $promotionEligibilityChecker, \
                 PromotionApplicatorInterface $promotionApplicator)",
            constructor,
        )
        .method(
            "isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionInterface $promotion): \
                 bool",
            is_eligible,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionEligibilityChecker", args[0].clone())?;
    this.set("promotionApplicator", args[1].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_subject = &args[0];
    let promotion = &args[1];
    if !promotion_subject
        .call("hasPromotion", &[promotion])?
        .is_truthy()
    {
        return this
            .get("promotionEligibilityChecker")?
            .call("isEligible", &[promotion_subject, promotion]);
    }
    this.get("promotionApplicator")?
        .call("revert", &[promotion_subject, promotion])?;
    let outcome = php::attempt(|| {
        this.get("promotionEligibilityChecker")?
            .call("isEligible", &[promotion_subject, promotion])
    });
    this.get("promotionApplicator")?
        .call("apply", &[promotion_subject, promotion])?;
    match outcome {
        Ok(value) => return Ok(value),
        Err(thrown) => return Err(thrown),
    }
}
