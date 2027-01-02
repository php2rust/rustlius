//! `GatewayAwareTrait`.
//!
//! Upstream: payum/core/Payum/Core/GatewayAwareTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn gateway_aware(class: Class) -> Class {
    class.property("protected $gateway").setter(
        r"setGateway(\Payum\Core\GatewayInterface $gateway)",
        "gateway",
    )
}
