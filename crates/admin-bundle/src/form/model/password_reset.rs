//! `PasswordReset`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Model/PasswordReset.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Model\PasswordReset";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?string $password = null")
        .getter("getPassword(): ?string", "password")
        .setter("setPassword(?string $password): void", "password")
        .register();
}
