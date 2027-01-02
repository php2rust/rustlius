//! `PayumEvents`.
//!
//! Upstream: payum/payum-bundle/PayumEvents.php

use php_class::constants;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\PayumEvents";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).register();
    constants::declare(
        CLASS,
        &[],
        &[
            (
                "GATEWAY_PRE_EXECUTE",
                Value::from("payum.gateway.pre_execute"),
            ),
            ("GATEWAY_EXECUTE", Value::from("payum.gateway.execute")),
            (
                "GATEWAY_POST_EXECUTE",
                Value::from("payum.gateway.post_execute"),
            ),
        ],
    );
}
