//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Shipping\Model\ShipmentInterface",
        &[],
        &[
            ("STATE_CART", Value::from("cart")),
            ("STATE_READY", Value::from("ready")),
            ("STATE_SHIPPED", Value::from("shipped")),
            ("STATE_CANCELLED", Value::from("cancelled")),
        ],
    );
    constants(
        r"Sylius\Component\Shipping\Model\ShippingMethodInterface",
        &[],
        &[
            ("CATEGORY_REQUIREMENT_MATCH_NONE", Value::Int(0)),
            ("CATEGORY_REQUIREMENT_MATCH_ANY", Value::Int(1)),
            ("CATEGORY_REQUIREMENT_MATCH_ALL", Value::Int(2)),
        ],
    );
    constants(
        r"Sylius\Component\Shipping\Repository\ShippingMethodRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Shipping\Calculator\DefaultCalculators",
        &[],
        &[
            ("FLAT_RATE", Value::from("flat_rate")),
            ("PER_UNIT_RATE", Value::from("per_unit_rate")),
        ],
    );
    constants(
        r"Sylius\Component\Shipping\Checker\Rule\TotalWeightGreaterThanOrEqualRuleChecker",
        &[],
        &[("TYPE", Value::from("total_weight_greater_than_or_equal"))],
    );
    constants(
        r"Sylius\Component\Shipping\Checker\Rule\TotalWeightLessThanOrEqualRuleChecker",
        &[],
        &[("TYPE", Value::from("total_weight_less_than_or_equal"))],
    );
    constants(
        r"Sylius\Component\Shipping\ShipmentTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_shipment")),
            ("TRANSITION_CREATE", Value::from("create")),
            ("TRANSITION_SHIP", Value::from("ship")),
            ("TRANSITION_CANCEL", Value::from("cancel")),
        ],
    );
}
