//! `PasswordResetRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Model/PasswordResetRequest.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Model\PasswordResetRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?string $email = null")
        .getter("getEmail(): ?string", "email")
        .setter("setEmail(?string $email): void", "email")
        .register();
}
