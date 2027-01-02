//! `GatewayAwareAction`.
//!
//! Upstream: payum/core/Payum/Core/Action/GatewayAwareAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Action\GatewayAwareAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[
            r"Payum\Core\Action\ActionInterface",
            r"Payum\Core\GatewayAwareInterface",
        ])
        .uses(crate::gateway_aware::gateway_aware)
        .register();
}
