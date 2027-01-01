//! `ResendShipmentConfirmationEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/ResendShipmentConfirmationEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\ResendShipmentConfirmationEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\CoreBundle\Command\ResendShipmentConfirmationEmail")
        .register();
}
