//! `ThemeAuthor`.
//!
//! Upstream: sylius/theme-bundle/src/Model/ThemeAuthor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Model\ThemeAuthor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?string $name = null")
        .property("private ?string $email = null")
        .property("private ?string $homepage = null")
        .property("private ?string $role = null")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getEmail(): ?string", "email")
        .setter("setEmail(?string $email): void", "email")
        .getter("getHomepage(): ?string", "homepage")
        .setter("setHomepage(?string $homepage): void", "homepage")
        .getter("getRole(): ?string", "role")
        .setter("setRole(?string $role): void", "role")
        .register();
}
