//! `ChangePassword`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/Model/ChangePassword.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Form\Model\ChangePassword";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?string $currentPassword = null")
        .property("private ?string $newPassword = null")
        .getter("getCurrentPassword(): ?string", "currentPassword")
        .setter(
            "setCurrentPassword(?string $password): void",
            "currentPassword",
        )
        .getter("getNewPassword(): ?string", "newPassword")
        .setter("setNewPassword(?string $password): void", "newPassword")
        .register();
}
