//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\ShippingBundle\Attribute\AsShippingCalculator",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.shipping_calculator"))],
    );
    constants(
        r"Sylius\Bundle\ShippingBundle\Attribute\AsShippingMethodResolver",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.shipping_method_resolver"),
        )],
    );
    constants(
        r"Sylius\Bundle\ShippingBundle\Attribute\AsShippingMethodRuleChecker",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.shipping_method_rule_checker"),
        )],
    );
}
