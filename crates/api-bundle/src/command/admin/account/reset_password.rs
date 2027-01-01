//! `ResetPassword`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Admin/Account/ResetPassword.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Admin\Account\ResetPassword";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\CoreBundle\Command\Admin\Account\ResetPassword")
        .register();
}
