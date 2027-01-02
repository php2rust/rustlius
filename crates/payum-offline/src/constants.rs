//! `Constants`.
//!
//! Upstream: payum/offline/Payum/Offline/Constants.php

use php_class::constants;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\Constants";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .method("private __construct()", |_, _| Ok(Value::Null))
        .register();
    constants::declare(
        CLASS,
        &[],
        &[
            ("FIELD_PAID", Value::from("paid")),
            ("FIELD_PAYOUT", Value::from("payout")),
            ("FIELD_STATUS", Value::from("status")),
            ("STATUS_CAPTURED", Value::from("captured")),
            ("STATUS_AUTHORIZED", Value::from("authorized")),
            ("STATUS_PAYEDOUT", Value::from("payedout")),
            ("STATUS_REFUNDED", Value::from("refunded")),
            ("STATUS_PENDING", Value::from("pending")),
            ("STATUS_CANCELED", Value::from("canceled")),
        ],
    );
}
