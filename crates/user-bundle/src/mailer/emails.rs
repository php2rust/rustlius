//! `Emails`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Mailer/Emails.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Mailer\Emails";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).register();
}
