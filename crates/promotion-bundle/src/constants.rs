//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\PromotionBundle\Attribute\AsCatalogPromotionVariantChecker",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.catalog_promotion.variant_checker"),
        )],
    );
    constants(
        r"Sylius\Bundle\PromotionBundle\Attribute\AsPromotionAction",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.promotion_action"))],
    );
    constants(
        r"Sylius\Bundle\PromotionBundle\Attribute\AsPromotionCouponEligibilityChecker",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.promotion_coupon_eligibility_checker"),
        )],
    );
    constants(
        r"Sylius\Bundle\PromotionBundle\Attribute\AsPromotionEligibilityChecker",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.promotion_eligibility_checker"),
        )],
    );
    constants(
        r"Sylius\Bundle\PromotionBundle\Attribute\AsPromotionRuleChecker",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.promotion_rule_checker"))],
    );
}
