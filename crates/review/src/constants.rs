//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Review\Model\ReviewInterface",
        &[],
        &[
            ("STATUS_NEW", Value::from("new")),
            ("STATUS_ACCEPTED", Value::from("accepted")),
            ("STATUS_REJECTED", Value::from("rejected")),
        ],
    );
}
