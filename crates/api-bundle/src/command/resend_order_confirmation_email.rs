//! `ResendOrderConfirmationEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/ResendOrderConfirmationEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\ResendOrderConfirmationEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\CoreBundle\Command\ResendOrderConfirmationEmail")
        .register();
}
