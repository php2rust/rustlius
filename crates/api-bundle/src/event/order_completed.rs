//! `OrderCompleted`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Event/OrderCompleted.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Event\OrderCompleted";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("$orderToken")
        .setter("__construct(string $orderToken)", "orderToken")
        .getter("orderToken(): string", "orderToken")
        .register();
}
