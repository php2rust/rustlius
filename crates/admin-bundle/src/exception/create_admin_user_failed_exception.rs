//! `CreateAdminUserFailedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Exception/CreateAdminUserFailedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Exception\CreateAdminUserFailedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("RuntimeException").register();
}
