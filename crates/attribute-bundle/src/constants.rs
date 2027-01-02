//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\AttributeBundle\Attribute\AsAttributeType",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.attribute.type"))],
    );
}
