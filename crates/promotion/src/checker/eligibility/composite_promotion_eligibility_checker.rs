//! `CompositePromotionEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/CompositePromotionEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\CompositePromotionEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private array $promotionEligibilityCheckers")
        .method(
            "__construct(array $promotionEligibilityCheckers)",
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
    let promotion_eligibility_checkers = &args[0];
    assert::not_empty(&[promotion_eligibility_checkers])?;
    assert::all_is_instance_of(&[
        promotion_eligibility_checkers,
        &Value::from(
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
        ),
    ])?;
    this.set(
        "promotionEligibilityCheckers",
        promotion_eligibility_checkers.clone(),
    )?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_subject = &args[0];
    let promotion = &args[1];
    for (_, promotion_eligibility_checker) in this.get("promotionEligibilityCheckers")?.pairs()? {
        if !promotion_eligibility_checker
            .call("isEligible", &[promotion_subject, promotion])?
            .is_truthy()
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
