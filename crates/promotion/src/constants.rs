//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Promotion\Repository\PromotionRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
        &[],
        &[("DEFAULT_COMPARISON_OPERATOR", Value::from(">="))],
    );
    constants(
        r"Sylius\Component\Promotion\Model\CatalogPromotionStates",
        &[],
        &[
            ("STATE_INACTIVE", Value::from("inactive")),
            ("STATE_PROCESSING", Value::from("processing")),
            ("STATE_ACTIVE", Value::from("active")),
        ],
    );
    constants(
        r"Sylius\Component\Promotion\Model\CatalogPromotionTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_catalog_promotion")),
            ("TRANSITION_PROCESS", Value::from("process")),
            ("TRANSITION_ACTIVATE", Value::from("activate")),
            ("TRANSITION_DEACTIVATE", Value::from("deactivate")),
        ],
    );
    constants(
        r"Sylius\Component\Promotion\Repository\CatalogPromotionRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Promotion\Repository\PromotionCouponRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
